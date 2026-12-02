"""Recount every flaw of the three dirty workbooks **from the cells written**, against the clean extracts, and compare
with their `salissures` sheet. Exit status 1 when a count differs: the sheet is the ground truth of a normalisation test,
so it must tell the truth. Kinds are matched by their stable key (the `clé` column), the key the normalisation rules
declare; a date read two ways is `ambiguous`, as the rules' node counts it. The recount itself (`recount`) is plain Python, played by `test_dirty_xlsx.py`."""
import collections
import csv
import datetime
import re
import sys

from common import path


MOJIBAKE = re.compile("Ã[\x80-\xbf]|Â[\xa0-\xbf]|â€")


def ambiguous_date(d):
    return d.day <= 12 and d.day != d.month


def date_kind(text, iso):
    """The key a written date counts under, from its clean ISO value; None when it is written ISO."""
    d = datetime.date.fromisoformat(iso[:10])
    text = str(text)
    if text in (d.strftime("%d/%m/%Y"), d.strftime("%m/%d/%Y")):
        return "ambiguous" if ambiguous_date(d) else ("date_dmy" if text == d.strftime("%d/%m/%Y") else "date_us")
    return {d.strftime("%d/%m/%y"): "date_dmy_short", d.strftime("%d %b %Y"): "date_month_en"}.get(text)


def mojibake(r, p):
    return any(isinstance(c, str) and MOJIBAKE.search(c) for c in r)


# book: (sheet, clean extract, key of a clean row, key of a written row, [(flaw name prefix, rule(row, clean row))])
BOOKS = {
    "food/store-export-dirty.xlsx": ("Rayons Magasin Centre", "food/products.csv", lambda p: p["code"], lambda r: str(r[0]), [
        ("ean_number", lambda r, p: isinstance(r[0], int)),
        ("aisle_abbreviated", lambda r, p: r[3] != p["family"]),
        ("price_text", lambda r, p: isinstance(r[5], str) and r[5].endswith(" €")),
        ("currency_glued", lambda r, p: isinstance(r[5], str) and not r[5].endswith(" €")),
        *[(k, lambda r, p, k=k: date_kind(r[7], p["last_record"]) == k) for k in ("date_dmy", "date_dmy_short", "date_month_en", "date_us", "ambiguous")],
        ("empty", lambda r, p: sum(1 for i, s in ((2, p["brands"]), (4, p["quantity_text"]), (5, p["price_median"])) if r[i] is None and s)),
        ("quantity_in_name", lambda r, p: bool(p["quantity_text"]) and (r[1] or "") == f"{p['name'] or ''} {p['quantity_text']}".upper()),
        ("missing_brand", lambda r, p: not p["brands"]),
        ("missing_quantity", lambda r, p: not p["quantity_text"]),
        ("missing_name", lambda r, p: not p["name"]),
        ("mojibake", mojibake)]),
    "rentals/concierge-dirty.xlsx": ("Suivi logements", "rentals/listings.csv", lambda p: f"https://www.airbnb.fr/rooms/{p['id']}", lambda r: r[0], [
        ("room_type_translated", lambda r, p: r[3] != p["room_type"]),
        ("neighbourhood_upper", lambda r, p: r[2] != p["neighbourhood_cleansed"]),
        *[(k, lambda r, p, k=k: date_kind(r[11], p["last_scraped"]) == k) for k in ("date_dmy", "date_dmy_short", "date_month_en", "date_us", "ambiguous")],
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
        ("km_k", lambda r, p: isinstance(r[7], str) and r[7].endswith("k km")),
        ("km_text", lambda r, p: isinstance(r[7], str) and not r[7].endswith("k km")),
        ("price_ht", lambda r, p: isinstance(r[8], str) and r[8].endswith("HT")),
        ("price_ttc_text", lambda r, p: isinstance(r[8], str) and r[8].endswith("TTC")),
        ("price_text", lambda r, p: isinstance(r[8], str) and not r[8].endswith(("HT", "TTC"))),
        ("year_in_version", lambda r, p: r[3] != p["version"]),
        ("year_mec", lambda r, p: str(r[6]).startswith("MEC")),
        ("month_year", lambda r, p: "/" in str(r[6])),
        ("mojibake", mojibake)]),
}


def recount(rows, clean_rows, key, cell_key, rules):
    """{flaw key: count} recounted from the written rows (an exact copy right after a row is a duplicate)."""
    clean = {key(p): p for p in clean_rows}
    stripped = {k.lstrip("0"): v for k, v in clean.items()}
    got, previous = collections.Counter(), None
    for r in rows:
        if r == previous:
            got["duplicate"] += 1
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
    for name in [n for n, _ in rules] + ["duplicate"]:
        expected = truth.get(name, 0)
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
