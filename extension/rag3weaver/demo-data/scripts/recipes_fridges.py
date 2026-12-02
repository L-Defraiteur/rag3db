"""« What can I cook with what is in my fridge? » on the Wikilivres recipes: the `{{i|…}}` tags completed by reading the
ingredient lines with the set's vocabulary, then the recipes that use the most of the fridge and ask the least else.
Writes `recipes/fridges.txt`."""
import collections
import json
import re
import unicodedata

from common import path

PANTRY = {"sel", "poivre", "huile", "huile d'olive", "eau", "beurre", "sucre", "farine", "vinaigre"}
SYNONYMS = {"feta": {"feta", "fromage de brebis"}, "oeuf": {"oeuf", "jaune d'oeuf", "blanc d'oeuf"},
            "pate": {"pate", "spaghetti", "tagliatelle", "penne", "macaroni"}, "lardon": {"lardon", "lard", "lard fume", "poitrine fumee", "bacon"},
            "creme fraiche": {"creme fraiche", "creme"}, "fromage": {"fromage", "gruyere", "emmental", "comte", "fromage rape"},
            "tomate": {"tomate", "coulis de tomate"}}
FRIDGES = [("1", ["oeuf", "courgette", "riz", "feta"]), ("2", ["pate", "tomate", "oignon", "ail", "lardon"]),
           ("3", ["pomme de terre", "poireau", "creme fraiche", "fromage"])]


def fold(s):
    return re.sub(r"\s+", " ", "".join(c for c in unicodedata.normalize("NFD", s.lower().replace("œ", "oe")) if unicodedata.category(c) != "Mn"))


def singular(x):
    return re.sub(r"(?<=[a-z]{3})(s|x)$", "", x)


def recognised(recipes):
    """Each recipe's ingredients: its tags (the first unnamed parameter of `{{i|…}}`), plus every term of the vocabulary
    read in its lines. Returns the vocabulary size and the mean per recipe before and after the reading."""
    for r in recipes:
        tags = set()
        for line in r["ingredient_lines"]:
            for args in re.findall(r"\{\{\s*i\s*\|([^}]+)\}\}", line):
                parts = [a for a in args.split("|") if "=" not in a]
                if parts:
                    tags.add(singular(fold(parts[0]).strip()))
        r["tags"] = tags
    vocab = {t for r in recipes for t in r["tags"]} | {"feta", "fromage de brebis", "riz", "oeuf"}
    for r in recipes:
        text = " ".join(re.sub(r"\{\{[^}]*\}\}", lambda m: m.group(0).split("|")[-1], l) for l in r["ingredient_lines"])
        words = " " + " ".join(singular(w) for w in re.findall(r"[a-z']+", fold(text))) + " "
        r["known"] = r["tags"] | {v for v in vocab if f" {v} " in words}
    return len(vocab), sum(len(r["tags"]) for r in recipes) / len(recipes), sum(len(r["known"]) for r in recipes) / len(recipes)


if __name__ == "__main__":
    recipes = [r for r in json.load(open(path("recipes", "structured.json"))) if r["source"].startswith("Wikilivres")]
    size, before, after = recognised(recipes)
    out = [f"Wikilivres: {size} terms; ingredients recognised per recipe: {before:.1f} by the tags alone, {after:.1f} with the reading of the lines"]
    for name, fridge in FRIDGES:
        target = set().union(*(SYNONYMS.get(i, {i}) for i in fridge))
        scored = []
        for r in recipes:
            if len(r["known"]) < 3:
                continue
            used, missing = r["known"] & target, r["known"] - target - PANTRY
            if len(used) >= 2:
                scored.append((len(used) - 0.3 * len(missing), r["title"], sorted(used), sorted(missing)))
        scored.sort(reverse=True)
        out.append(f"\n### Fridge {name}: {', '.join(fridge)} — {len(scored)} recipes use at least two of them")
        out += [f"  - {t}: uses {', '.join(u)}; missing {', '.join(m) or 'nothing'}" for _, t, u, m in scored[:4]]
    text = "\n".join(out) + "\n"
    open(path("recipes", "fridges.txt"), "w").write(text)
    print(text)
