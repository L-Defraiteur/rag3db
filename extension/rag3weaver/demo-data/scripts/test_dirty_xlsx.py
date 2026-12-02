"""Witness of `dirty_xlsx.py`, plain Python (no openpyxl): the three workbooks are drawn on small fixtures, their rows are
taken before the write, and `check_dirty_xlsx.recount` recounts every flaw from the written cells. The `salissures`
sheet must say exactly that — banc found « rayon abrégé : 0 » beside 2,196 renamed aisles, then a version text broken by
the source (« Ã\xa0 », UTF-8 read as Latin-1) counted nowhere (2 December 2026). Every kind carries a stable key
(the `clé` column), which this witness and `check_dirty_xlsx.py` judge by. The keys are those the normalisation rules
declare (G's `NormalizeTableNode`): one key per kind with its own factor (price HT, thousands of km…), and a date that
two declared formats read differently (11/05/2026) is `ambiguous`, not under its format's key."""
import csv
import os
import random
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

FAMILIES = ["boissons", "hygiène et beauté", "petit-déjeuner et céréales", "fruits et légumes", "animaux", "maison et autres"]


def fixtures(d):
    rnd = random.Random(5)
    os.makedirs(f"{d}/food"), os.makedirs(f"{d}/rentals"), os.makedirs(f"{d}/cars")
    with open(f"{d}/food/products.csv", "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["family", "code", "name", "brands", "quantity_text", "price_median", "stores", "last_record"])
        for i in range(400):
            w.writerow([FAMILIES[i % 6], f"{'0' if i % 7 == 0 else '3'}{i:012d}", "" if i % 23 == 0 else f"Produit {i}", "" if i % 17 == 0 else f"Marque {i % 9}",
                        "" if i % 11 == 0 else f"{rnd.randint(1, 9)}00 g", f"{rnd.uniform(0.3, 20):.2f}", rnd.randint(1, 9), f"2026-0{1 + i % 9}-1{i % 9}"])
    with open(f"{d}/rentals/listings.csv", "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["id", "city", "neighbourhood_cleansed", "room_type", "accommodates", "bedrooms", "bathrooms_text", "price", "minimum_nights",
                    "review_scores_rating", "license", "last_scraped"])
        for i in range(300):
            w.writerow([1000 + i, "Lyon", "Croix-Rousse" if i % 2 else "Part-Dieu", ["Entire home/apt", "Private room", "Shared room", "Hotel room"][i % 4],
                        2, 1, "" if i % 13 == 0 else "1 bath", "" if i % 3 == 0 else f"${50 + i}.00", 2, 4.8, "" if i % 4 == 0 else "6938100000000", "2026-09-17"])
    with open(f"{d}/cars/listings.csv", "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["listing", "make", "model", "version", "energy", "gearbox", "year", "mileage_km", "price", "condition", "colour", "city"])
        for i in range(300):
            version = "M4 Competition CoupÃ©" if i % 10 == 0 else "Version"  # the ADEME source carries such mojibake
            w.writerow([f"VO-{i:05d}", ["B.M.W.", "RENAULT", "CITROEN", "DS"][i % 4], "CLIO" if i % 2 else "C3", version, ["GAZOLE", "ESSENCE", "ELECTRIC"][i % 3],
                        "AUTOMATIQUE", 2018 + i % 8, 10000 + 997 * i, 5000 + 37 * i, "bon état", "gris", "Lyon"])


def main():
    with tempfile.TemporaryDirectory() as d:
        os.environ["DEMO_DATA_DIR"] = d
        fixtures(d)
        import check_dirty_xlsx
        import dirty_xlsx
        written = {}
        dirty_xlsx.workbook = lambda dest, title, headers, rows, flaws: written.__setitem__(os.path.relpath(dest, d), (rows, flaws))
        random.seed(42)
        dirty_xlsx.store(), dirty_xlsx.concierge(), dirty_xlsx.dealer()
        failures = []
        for book, (sheet, clean_csv, key, cell_key, rules) in check_dirty_xlsx.BOOKS.items():
            rows, flaws = written[book]
            truth = {key: n for (key, _label, _origin), n in flaws.items()}
            got = check_dirty_xlsx.recount(rows, list(csv.DictReader(open(os.path.join(d, clean_csv)))), key, cell_key, rules)
            for name, recounted, sheet_count in check_dirty_xlsx.differences(book, got, truth):
                failures.append(f"{book}: « {name} »: the cells show {recounted}, the sheet says {sheet_count}")
            missing = [name for name, _ in rules if got[name] and not any(k == name or k.startswith(name + "_") for k in truth)]
            failures += [f"{book}: « {name} » is in the cells but not in the sheet" for name in missing]
        if not any(k[0] == "mojibake" for k in written["cars/dealer-stock-dirty.xlsx"][1]):
            failures.append("cars: the mojibake of the source is not counted")
        expected_keys = {"food/store-export-dirty.xlsx": {"price_text", "currency_glued", "ean_number", "date_dmy", "date_us", "ambiguous", "empty", "duplicate", "aisle_abbreviated", "quantity_in_name"},
                         "cars/dealer-stock-dirty.xlsx": {"price_ht", "price_ttc_text", "price_text", "km_k", "km_text", "year_mec", "month_year", "duplicate"}}
        for book, keys in expected_keys.items():
            written_keys = {k[0] for k in written[book][1]}
            failures += [f"{book}: no « {k} » key (the rules' key)" for k in sorted(keys - written_keys)]
    if failures:
        print("\n".join(failures))
        sys.exit(1)
    print("the three sheets count what the cells show")


if __name__ == "__main__":
    main()
