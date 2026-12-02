"""Harvest the recipes of the English Wikibooks Cookbook and of the French Wikilivres « Livre de cuisine » (CC BY-SA 4.0):
wikitext, revision, URL and page image, 50 pages a call, one call at a time. Writes `recipes/wikibooks-en.jsonl` and
`recipes/wikilivres-fr.jsonl`. The pages change: a later harvest gives later revisions (each line keeps its revision)."""
import json
import sys

from common import limit, path, wikimedia


def members(base, category, seen, depth=0):
    pages, cont = [], {}
    while True:
        r = wikimedia(base, action="query", list="categorymembers", cmtitle=category, cmlimit=500, **cont)
        for x in r["query"]["categorymembers"]:
            if x["ns"] == 14 and depth < 3 and x["title"] not in seen:
                seen.add(x["title"])
                pages += members(base, x["title"], seen, depth + 1)
            elif x["ns"] != 14:
                pages.append(x["title"])
        if "continue" not in r:
            return pages
        cont = {"cmcontinue": r["continue"]["cmcontinue"]}


def harvest(base, titles, out):
    with open(out, "w") as f:
        for i in range(0, len(titles), 50):
            r = wikimedia(base, action="query", prop="revisions|pageimages|info", rvprop="content|ids", rvslots="main",
                          piprop="name", inprop="url", titles="|".join(titles[i:i + 50]))
            for p in r["query"]["pages"].values():
                if "revisions" in p:
                    rev = p["revisions"][0]
                    f.write(json.dumps({"title": p["title"], "url": p.get("fullurl"), "revision": rev["revid"], "image": p.get("pageimage"),
                                        "wikitext": rev["slots"]["main"]["*"]}, ensure_ascii=False) + "\n")
            print(base, i, file=sys.stderr, flush=True)


if __name__ == "__main__":
    en = sorted(t for t in set(members("https://en.wikibooks.org", "Category:Recipes", set())) if t.startswith("Cookbook:"))[: limit()]
    print("en", len(en), file=sys.stderr)
    harvest("https://en.wikibooks.org", en, path("recipes", "wikibooks-en.jsonl"))
    fr = set()
    for c in ["Catégorie:Recettes par type de plat", "Catégorie:Recettes par régime alimentaire", "Catégorie:Recettes par occasion", "Catégorie:Recettes par origine"]:
        fr |= set(members("https://fr.wikibooks.org", c, set()))
    fr = sorted(t for t in fr if t.startswith("Livre de cuisine/"))[: limit()]
    print("fr", len(fr), file=sys.stderr)
    harvest("https://fr.wikibooks.org", fr, path("recipes", "wikilivres-fr.jsonl"))
