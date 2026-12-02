"""Match the recipes' ingredients to the Wikidata foods linked to an Open Food Facts category. Writes
`wikidata/ingredients-to-off-categories.csv` and prints the coverage."""
import collections
import csv
import json
import re
import unicodedata

from common import path


def fold(s):
    return re.sub(r"\s+", " ", "".join(c for c in unicodedata.normalize("NFD", s.lower().replace("œ", "oe")) if unicodedata.category(c) != "Mn")).strip()


def singular(x):
    return " ".join(re.sub(r"(?<=[a-z]{3})(s|x)$", "", w) for w in x.split())


if __name__ == "__main__":
    foods = json.load(open(path("wikidata", "foods-with-off-category.json")))
    index = {"fr": {}, "en": {}}
    for w in foods:
        qid = w["item"].rsplit("/", 1)[1]
        for lang in ("fr", "en"):
            for name in [w.get(f"label_{lang}", "")] + (w.get(f"alias_{lang}") or "").split("|"):
                if name and not re.match(r"^Q\d+$", name):
                    index[lang].setdefault(singular(fold(name)), (qid, w["off"], w.get(f"label_{lang}") or name))
    recipes = json.load(open(path("recipes", "structured.json")))
    matched = {}
    for lang, source in (("fr", "Wikilivres"), ("en", "Wikibooks")):
        vocab = collections.Counter(singular(fold(i)) for r in recipes if r["source"].startswith(source) for i in r["ingredients"])
        found = {v: index[lang][v] for v in vocab if v in index[lang]}
        hits = sum(n for v, n in vocab.items() if v in found)
        print(f"{source}: {len(found)} of {len(vocab)} terms matched ({100 * len(found) / len(vocab):.0f} %), {100 * hits / sum(vocab.values()):.0f} % of the occurrences")
        print("  most frequent unmatched:", [v for v, _ in vocab.most_common(200) if v not in found][:20])
        matched[lang] = found
    with open(path("wikidata", "ingredients-to-off-categories.csv"), "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["language", "recipe_ingredient", "wikidata", "label", "off_category"])
        for lang, found in matched.items():
            for v, (qid, off, label) in sorted(found.items()):
                w.writerow([lang, v, qid, label, f"en:{off}"])
