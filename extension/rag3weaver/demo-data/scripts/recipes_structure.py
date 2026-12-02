"""Structure the harvested recipes: canonical ingredients (the Cookbook's links, Wikilivres' `{{i|…}}` tags), time,
servings, difficulty, categories, page image. Writes `recipes/structured.json` and prints what it measures."""
import collections
import json
import re
import unicodedata

from common import path

# Cookbook links that are units or techniques, not ingredients.
NOT_INGREDIENTS = {"cup", "teaspoon", "tablespoon", "ounce", "pound", "gram", "liter", "litre", "milliliter", "pinch",
                   "mince", "dice", "chop", "slice", "julienne", "boil", "fry", "bake", "simmer", "sauté", "saute", "whisk", "stir",
                   "knead", "grate", "peel", "roast", "grill", "blanch", "marinate", "fold", "season", "beat", "braise", "poach",
                   "steam", "toast", "cream", "puree", "purée", "zest", "strain", "drain", "melt"}


def ingredient_lines(wikitext, headings):
    m = re.search(r"==\s*(%s)\s*==(.*?)(\n==[^=]|\Z)" % "|".join(headings), wikitext, re.S | re.I)
    return [l.strip("*# ").strip() for l in m.group(2).splitlines() if l.strip().startswith(("*", "#"))] if m else []


def fold(s):
    return "".join(c for c in unicodedata.normalize("NFD", s.lower().strip()) if unicodedata.category(c) != "Mn")


def singular(x):
    return re.sub(r"(?<=[a-z]{3})(s|x)$", "", x)


if __name__ == "__main__":
    recipes = []
    for line in open(path("recipes", "wikilivres-fr.jsonl")):
        p = json.loads(line)
        lines = ingredient_lines(p["wikitext"], ["Ingrédients", "Ingredients"])
        tags = sorted({singular(fold(t)) for l in lines for t in re.findall(r"\{\{\s*i\s*\|([^|}]+)", l) if "=" not in t})
        recipes.append({"source": "Wikilivres (fr)", "title": p["title"].split("/", 1)[-1], "url": p["url"], "revision": p["revision"],
                        "licence": "CC BY-SA 4.0", "image": p["image"], "ingredient_lines": lines, "ingredients": tags,
                        "categories": re.findall(r"\[\[Catégorie:([^|\]]+)", p["wikitext"]), "servings": None, "time": None, "difficulty": None})
    for line in open(path("recipes", "wikibooks-en.jsonl")):
        p = json.loads(line)
        wt = p["wikitext"]
        lines = ingredient_lines(wt, ["Ingredients"])
        links = sorted({t.strip().lower() for l in lines for t in re.findall(r"\[\[\s*Cookbook\s*:\s*([^|\]]+)", l)
                        if t.strip().lower() not in NOT_INGREDIENTS and not t.strip().lower().endswith("ing") and len(t.strip()) > 1})
        s = re.search(r"\{\{\s*recipe ?summary(.*?)\}\}", wt, re.S | re.I)
        field = lambda k: ((re.search(k + r"\s*=\s*([^|\n}]*)", s.group(1)) or [None, None])[1] or "").strip() or None if s else None
        recipes.append({"source": "Wikibooks Cookbook (en)", "title": p["title"].split(":", 1)[-1], "url": p["url"], "revision": p["revision"],
                        "licence": "CC BY-SA 4.0", "image": p["image"], "ingredient_lines": lines, "ingredients": links,
                        "categories": [c.strip() for c in re.findall(r"\[\[Category:([^|\]]+)", wt)] + ([field("category")] if field("category") else []),
                        "servings": field("servings"), "time": field("time"), "difficulty": field("difficulty")})
    json.dump(recipes, open(path("recipes", "structured.json"), "w"), ensure_ascii=False)
    for src in ["Wikilivres (fr)", "Wikibooks Cookbook (en)"]:
        rs = [r for r in recipes if r["source"] == src]
        vocab = collections.Counter(i for r in rs for i in r["ingredients"])
        print(f"== {src}: {len(rs)} pages; {sum(1 for r in rs if r['ingredient_lines'])} with an ingredient list, "
              f"{sum(1 for r in rs if len(r['ingredients']) >= 3)} with at least 3 tagged ingredients; {sum(1 for r in rs if r['image'])} with a page image")
        print(f"   vocabulary {len(vocab)}; most frequent {vocab.most_common(12)}")
