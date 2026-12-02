"""Witness of `recipes_wikidata.py`, plain Python: the hand-written synonym table (`ingredient-synonyms.json`) fills
what Wikidata misses (ca, 2 December 2026: sugar, crème fraîche, beef, lardons), and Wikidata keeps its matches."""
import csv
import json
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))

if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as d:
        os.makedirs(f"{d}/recipes"), os.makedirs(f"{d}/wikidata")
        json.dump([{"item": "http://www.wikidata.org/entity/Q182760", "off": "feta", "label_fr": "feta", "label_en": "feta"}], open(f"{d}/wikidata/foods-with-off-category.json", "w"))
        json.dump([{"source": "Wikilivres (fr)", "ingredients": ["sucre", "creme fraiche", "boeuf", "lardon", "feta", "persil"]},
                   {"source": "Wikibooks Cookbook (en)", "ingredients": ["sugar", "beef", "feta"]}], open(f"{d}/recipes/structured.json", "w"))
        r = subprocess.run([sys.executable, os.path.join(HERE, "recipes_wikidata.py")], env=dict(os.environ, DEMO_DATA_DIR=d), capture_output=True, text=True)
        if r.returncode:
            print(r.stdout, r.stderr)
            sys.exit(1)
        got = {(row["language"], row["recipe_ingredient"]): row["off_category"] for row in csv.DictReader(open(f"{d}/wikidata/ingredients-to-off-categories.csv"))}
        expected = {("fr", "sucre"): "en:sugars", ("fr", "creme fraiche"): "en:cremes-fraiches", ("fr", "boeuf"): "en:beef", ("fr", "lardon"): "en:lardons",
                    ("fr", "feta"): "en:feta", ("en", "sugar"): "en:sugars", ("en", "beef"): "en:beef", ("en", "feta"): "en:feta"}
        wrong = {k: (got.get(k), v) for k, v in expected.items() if got.get(k) != v}
        if ("fr", "persil") in got:
            wrong[("fr", "persil")] = (got[("fr", "persil")], None)
        if wrong:
            print("ingredient → (got, expected):", wrong)
            sys.exit(1)
        print("the hand-written synonyms fill the gaps; Wikidata keeps its matches")
