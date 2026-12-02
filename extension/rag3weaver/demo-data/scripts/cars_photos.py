"""One free photo per model of `cars/listings.csv`, searched on Wikimedia Commons: CC0, CC BY or public domain only
(no CC BY-SA), one call at a time. Writes `cars/commons-photos.json` (file, licence, author, page) and `cars/photos/`."""
import collections
import csv
import json
import re
import sys

from common import download_images, limit, path, wikimedia

NAMES = {"B.M.W.": "BMW", "MERCEDES": "Mercedes-Benz", "CITROEN": "Citroën", "ALFA ROMEO": "Alfa Romeo", "LAND ROVER": "Land Rover",
         "ASTON MARTIN": "Aston Martin", "ROLLS ROYC": "Rolls-Royce", "DS": "DS Automobiles", "MG": "MG Motor"}
FREE = re.compile(r"^(CC0|CC BY \d|CC BY-\d|Public domain|PD)", re.I)

if __name__ == "__main__":
    listings = list(csv.DictReader(open(path("cars", "listings.csv"))))
    models = sorted({(a["make"], a["model"]) for a in listings})[: limit()]
    found = {}
    for make, model in models:
        try:
            pages = wikimedia("https://commons.wikimedia.org", pause=3, action="query", generator="search",
                              gsrsearch=f"{NAMES.get(make, make.title())} {model.title()} filetype:bitmap", gsrnamespace=6, gsrlimit=15,
                              prop="imageinfo", iiprop="url|extmetadata", iiurlwidth=640).get("query", {}).get("pages", {})
        except Exception as e:
            print("refused", make, model, e, file=sys.stderr)
            pages = {}
        choice = None
        for p in sorted(pages.values(), key=lambda p: p.get("index", 99)):
            ii = (p.get("imageinfo") or [{}])[0]
            md = ii.get("extmetadata", {})
            licence = md.get("LicenseShortName", {}).get("value", "")
            if FREE.match(licence) and "SA" not in licence.upper():
                choice = {"file": p["title"], "licence": licence, "author": re.sub("<[^>]+>", "", md.get("Artist", {}).get("value", "")).strip(),
                          "page": ii.get("descriptionurl"), "image": ii.get("thumburl") or ii.get("url")}
                break
        found[f"{make}|{model}"] = choice
    json.dump(found, open(path("cars", "commons-photos.json"), "w"), ensure_ascii=False, indent=1)
    ok = {k: v for k, v in found.items() if v}
    print(len(models), "models;", len(ok), "with a CC0 / CC BY / public-domain photo")
    print("licences", collections.Counter(v["licence"] for v in ok.values()).most_common())
    saved = download_images([(re.sub(r"[^A-Za-z0-9]+", "-", k).strip("-"), v["image"]) for k, v in ok.items()], path("cars", "photos"), pause=2)
    print("photos saved", saved)
    print("listings whose model has a photo", sum(1 for a in listings if found.get(f"{a['make']}|{a['model']}")), "of", len(listings))
