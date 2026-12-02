"""About 2,000 recipes: every Wikilivres recipe with at least 3 ingredient lines, completed by Cookbook recipes spread over
its categories. Each row carries its CC BY-SA attribution. Writes `recipes/recipes.csv`."""
import collections
import csv
import json
import random

from common import path

if __name__ == "__main__":
    random.seed(11)
    recipes = json.load(open(path("recipes", "structured.json")))
    fr = [r for r in recipes if r["source"].startswith("Wikilivres") and len(r["ingredient_lines"]) >= 3]
    en = [r for r in recipes if r["source"].startswith("Wikibooks") and len(r["ingredients"]) >= 3]
    by_category = collections.defaultdict(list)
    for r in en:
        by_category[r["categories"][-1] if r["categories"] else "?"].append(r)
    chosen, room = [], 2000 - len(fr)
    while len(chosen) < room and any(by_category.values()):
        for cat in list(by_category):
            if by_category[cat] and len(chosen) < room:
                chosen.append(by_category[cat].pop(random.randrange(len(by_category[cat]))))
    with open(path("recipes", "recipes.csv"), "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["source", "title", "url", "revision", "licence", "attribution", "commons_image", "categories", "servings", "time",
                    "difficulty", "canonical_ingredients", "ingredient_lines"])
        for r in fr + chosen:
            book = r["source"].split(" (")[0]
            w.writerow([r["source"], r["title"], r["url"], r["revision"], r["licence"],
                        f"Contributors of {book}, “{r['title']}”, {r['url']} (revision {r['revision']}), {r['licence']}",
                        r["image"] or "", "|".join(r["categories"]), r["servings"] or "", r["time"] or "", r["difficulty"] or "",
                        "|".join(r["ingredients"]), " ¶ ".join(r["ingredient_lines"])])
    print(len(fr), "fr +", len(chosen), "en =", len(fr) + len(chosen))
