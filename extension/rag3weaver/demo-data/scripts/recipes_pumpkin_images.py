"""A free image for each pumpkin or squash recipe: the recipe's page image when it is free, else a Commons search on the
title. Each image keeps its licence (CC BY-SA kept but flagged: share-alike) and a guess: `sure` (the page image),
`likely` (the file name repeats the recipe), `to check by eye` (nothing in common: many such matches are wrong).
**No image is usable until it has been looked at**: `../pumpkin-images-reviewed.json` holds the review of each Commons
file (kept or set aside, with its reason); a kept image used by a second recipe is a duplicate, and an image nobody
reviewed is never usable. Writes `recipes/pumpkin-images.json` (with `review` and `usable`) and `recipes/pumpkin-images/`."""
import collections
import json
import os
import re
import unicodedata

from common import download_images, limit, path, wikimedia

SQUASH = re.compile(r"citrouille|potiron|\bcourges?\b|courge musquee|potimarron|butternut|pumpkin|squash", re.I)
FREE = re.compile(r"^(CC0|CC BY(-SA)? [0-9.]+( [a-z]{2})?|Public domain|PD.*)$", re.I)
STOPWORDS = {"de", "du", "la", "le", "les", "au", "aux", "a", "et", "with", "and", "the", "of", "in", "for", "soup", "soupe", "kids", "one", "hour"}


def fold(s):
    return "".join(c for c in unicodedata.normalize("NFD", s.lower().replace("œ", "oe")) if unicodedata.category(c) != "Mn")


REVIEWS = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "pumpkin-images-reviewed.json")


def apply_reviews(found, reviews):
    """Each image gets `review` (kept, set aside, duplicate, not reviewed) and `usable`: kept, and its first use only."""
    used = set()
    for key, choice in found.items():
        if not choice:
            continue
        name = choice["file"].removeprefix("File:")
        review = reviews.get(name)
        if review is None:
            choice.update(review="not reviewed", reason="nobody has looked at it yet", usable=False)
        elif review["review"] == "kept" and name in used:
            choice.update(review="duplicate", reason="the same image already shows another recipe", usable=False)
        else:
            choice.update(review=review["review"], reason=review["reason"], usable=review["review"] == "kept")
            if review["review"] == "kept":
                used.add(name)
    return found


def image_info(titles):
    q = wikimedia("https://commons.wikimedia.org", pause=2, action="query", prop="imageinfo", iiprop="url|extmetadata", iiurlwidth=800, titles="|".join(titles))
    out = {}
    for p in q["query"]["pages"].values():
        ii = (p.get("imageinfo") or [{}])[0]
        md = ii.get("extmetadata", {})
        out[p["title"]] = {"file": p["title"], "licence": md.get("LicenseShortName", {}).get("value", ""),
                           "author": re.sub("<[^>]+>", "", md.get("Artist", {}).get("value", "")).strip(),
                           "page": ii.get("descriptionurl"), "image": ii.get("thumburl") or ii.get("url")}
    return out


def verdict(title, choice):
    if choice["origin"] == "page image":
        return "sure"
    words = {w for w in re.findall(r"[a-z]{4,}", fold(re.sub(r"\(.*?\)", "", title))) if w not in STOPWORDS}
    name = fold(choice["file"])
    if words & set(re.findall(r"[a-z]{4,}", name)) or (SQUASH.search(name) and SQUASH.search(fold(title))):
        return "likely"
    return "to check by eye"


if __name__ == "__main__":
    recipes = json.load(open(path("recipes", "structured.json")))
    squash = [r for r in recipes if any(SQUASH.search(fold(i)) for i in r["ingredients"] + r["ingredient_lines"]) or SQUASH.search(fold(r["title"]))][: limit()]
    found = {}
    for r in squash:
        choice = None
        if r["image"]:
            i = image_info(["File:" + r["image"]]).get("File:" + r["image"].replace("_", " "))
            if i and FREE.match(i["licence"]):
                choice = dict(i, origin="page image")
        if not choice:
            title = re.sub(r"\s*(I|II|III|\d)$", "", re.sub(r"\(.*?\)", "", r["title"])).strip()
            names = [x["title"] for x in wikimedia("https://commons.wikimedia.org", pause=2, action="query", list="search",
                                                   srsearch=f"{title} filetype:bitmap", srnamespace=6, srlimit=8)["query"]["search"]]
            infos = image_info(names) if names else {}
            for n in names:
                if infos.get(n) and FREE.match(infos[n]["licence"]):
                    choice = dict(infos[n], origin=f"Commons search “{title}”")
                    break
        if choice:
            choice["verdict"] = verdict(r["title"], choice)
        found[f"{r['source']}|{r['title']}"] = choice
    apply_reviews(found, json.load(open(REVIEWS))["images"])
    json.dump(found, open(path("recipes", "pumpkin-images.json"), "w"), ensure_ascii=False, indent=1)
    ok = {k: v for k, v in found.items() if v}
    print(len(found), "squash recipes;", dict(collections.Counter(v["verdict"] for v in ok.values())), "; without a free image:", len(found) - len(ok))
    kept = [v for v in ok.values() if v["verdict"] != "to check by eye"]
    print("sure or likely, by licence", collections.Counter(v["licence"] for v in kept).most_common(), "; share-alike:", sum(1 for v in kept if "SA" in v["licence"].upper()))
    for k, v in ok.items():
        if v["verdict"] == "to check by eye":
            print("  to check:", k.split("|", 1)[1], "→", v["file"][5:])
    print("after review:", dict(collections.Counter(v["review"] for v in ok.values())), "; usable:", sum(1 for v in ok.values() if v["usable"]))
    print("saved", download_images([(re.sub(r"[^a-z0-9]+", "-", fold(k)).strip("-")[:80], v["image"]) for k, v in ok.items()], path("recipes", "pumpkin-images"), pause=2))
