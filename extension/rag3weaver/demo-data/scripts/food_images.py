"""The front image of each product of `food/products.csv`, from the product API of Open Food Facts or of its sister base
(Open Beauty, Open Products, Open Pet Food Facts), under 90 calls a minute; then a check of every image and a sample of
25 per family in `food/image-sample/`. Writes `food/products-api.json` and `food/front-image-status.json`.
A product is `not found` only on a 404; a transient error is retried, never counted as a missing product."""
import collections
import csv
import json
import os
import random
import sys
import time
import urllib.error

from common import check_images, download_images, get, limit, path

BASES = {"hygiène et beauté": "https://world.openbeautyfacts.org", "maison et autres": "https://world.openproductsfacts.org",
         "animaux": "https://world.openpetfoodfacts.org"}
FIELDS = "image_front_url,image_url,product_name_fr,generic_name_fr,ingredients_text_fr,allergens_tags,stores"

if __name__ == "__main__":
    rows = list(csv.DictReader(open(path("food", "products.csv"))))[: limit()]
    api_file = path("food", "products-api.json")
    api = json.load(open(api_file)) if os.path.exists(api_file) else {}
    for i, r in enumerate(rows):
        if r["code"] in api:
            continue
        base = BASES.get(r["family"], "https://world.openfoodfacts.org")
        try:
            d = json.loads(get(f"{base}/api/v2/product/{r['code']}?fields={FIELDS}"))
            api[r["code"]] = d.get("product", {}) if d.get("status") == 1 else None
        except urllib.error.HTTPError as e:
            if e.code == 404:
                api[r["code"]] = None
            else:
                print("no answer", r["code"], e, file=sys.stderr)
        except Exception as e:
            print("no answer", r["code"], e, file=sys.stderr)
        time.sleep(0.67)
        if i % 200 == 0:
            json.dump(api, open(api_file, "w"), ensure_ascii=False)
            print(i, file=sys.stderr, flush=True)
    json.dump(api, open(api_file, "w"), ensure_ascii=False)
    status = check_images([(r["code"], (api.get(r["code"]) or {}).get("image_front_url")) for r in rows])
    json.dump(status, open(path("food", "front-image-status.json"), "w"), indent=0)
    per_family = collections.defaultdict(collections.Counter)
    for r in rows:
        per_family[r["family"]][status[r["code"]]] += 1
    print("all", len(rows), dict(collections.Counter(status.values())))
    for family, counts in per_family.items():
        print(f"  {family:40s} {dict(counts)}")
    print("not found in the API", sum(1 for r in rows if r["code"] in api and api[r["code"]] is None))
    random.seed(7)
    sample = []
    for family in per_family:
        ok = [r for r in rows if r["family"] == family and status[r["code"]] == "ok"]
        sample += [(r["code"], api[r["code"]]["image_front_url"]) for r in random.sample(ok, min(25, len(ok)))]
    print("sample saved", download_images(sample, path("food", "image-sample")), "of", len(sample))
