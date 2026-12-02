"""« What can I cook with what is in my fridge? » on the Wikilivres recipes. The rules, which a fridge witness applies
as they are (2 December 2026):
- **one table**, `../ingredient-synonyms.json`: a term of an entry stands for the entry; a fridge term covers a recipe
  ingredient when both have the same Open Food Facts category, else when their normalised forms are equal;
- **normalisation**: lower case, « œ » → « oe », accents removed, apostrophes split (« d'eau » reads « d eau »), then
  the singular word by word (a final « s » or « x » after at least three letters), for tags, lines, the table and fridge
  terms alike;
- **reading a recipe**: its `{{i|…}}` tags (the first unnamed parameter), then its lines read against the vocabulary
  (the tags of every recipe, the table, the pantry, the fridge), **the longest expression first**: « pommes de terre »
  is not also « pomme »;
- **the pantry** (`PANTRY`) is never missing;
- **ingredients count by identity** (« ail » and « gousse d'ail » are one), and **a line where nothing is recognised is
  missing under its own text**: a recipe never « misses nothing » because its gorgonzola is unknown;
- **« pâtes » keeps its plural** (the table's `keep_plural`): singular, it would be a pizza dough;
- **ranking**: missing ascending, then used descending, then title ascending; a recipe needs at least 3 recognised
  ingredients and uses at least 2 of the fridge.
Writes `recipes/fridges.txt`."""
import json
import os
import re
import unicodedata

from common import path

TABLE = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "ingredient-synonyms.json")
PANTRY = ["sel", "poivre", "huile", "huile d'olive", "eau", "beurre", "sucre", "farine", "vinaigre"]
FRIDGES = [("1", ["œufs", "courgettes", "riz", "feta"]), ("2", ["pâtes", "tomates", "oignon", "ail", "lardons"]),
           ("3", ["pommes de terre", "poireau", "crème fraîche", "fromage"])]
LONGEST = 5  # words in the longest expression looked for


def fold(s):
    return "".join(c for c in unicodedata.normalize("NFD", s.lower().replace("œ", "oe")) if unicodedata.category(c) != "Mn")


KEEP_PLURAL = {fold(w) for w in json.load(open(TABLE)).get("keep_plural", [])}


def normalise(s):
    return " ".join(w if w in KEEP_PLURAL else re.sub(r"(?<=[a-z]{3})(s|x)$", "", w) for w in re.findall(r"[a-z]+", fold(s)))


def load_table():
    """{normalised term: (head form, off_category)} from the French and English terms of each entry."""
    table = {}
    for entry in json.load(open(TABLE))["entries"]:
        head = normalise(entry["fr"][0])
        for term in entry["fr"] + entry["en"]:
            table.setdefault(normalise(term), (head, entry["off_category"]))
    return table


def identity(term, table):
    """What two ingredients are compared by: the category when the table knows the term, else its form."""
    head, category = table.get(term, (term, None))
    return category or head


def read_line(text, vocabulary):
    """The vocabulary's expressions in a normalised line, the longest first: their words are not read again."""
    words, found, i = text.split(), set(), 0
    while i < len(words):
        for n in range(min(LONGEST, len(words) - i), 0, -1):
            phrase = " ".join(words[i:i + n])
            if phrase in vocabulary:
                found.add(phrase)
                i += n
                break
        else:
            i += 1
    return found


def tags_of(r):
    out = set()
    for line in r["ingredient_lines"]:
        for args in re.findall(r"\{\{\s*i\s*\|([^}]+)\}\}", line):
            parts = [a for a in args.split("|") if "=" not in a]
            if parts:
                out.add(normalise(parts[0]))
    return out


def recognise(recipes, extra=()):
    """Each recipe gets `known`: its tags, and the vocabulary read in its lines (tags shown by their display text); and
    `unknown_lines`: the lines where nothing is recognised, by their shown text."""
    table = load_table()
    vocabulary = set(table) | {normalise(p) for p in PANTRY} | {normalise(e) for e in extra}
    for r in recipes:
        r["tags"] = tags_of(r)
        vocabulary |= r["tags"]
    for r in recipes:
        known, unknown = set(r["tags"]), []
        for line in r["ingredient_lines"]:
            shown = re.sub(r"\{\{[^}]*\}\}", lambda m: m.group(0).strip("{}").split("|")[-1], line)
            found = read_line(normalise(shown), vocabulary) | tags_of({"ingredient_lines": [line]})
            known |= found
            if not found:
                unknown.append(shown.strip())
        r["known"], r["unknown_lines"] = known, unknown
    return recipes


def rank(fridge, recipes):
    """[(title, used, missing)] by the rules of the module's documentation."""
    table = load_table()
    recognise(recipes, extra=fridge)
    have = {identity(normalise(t), table) for t in fridge}
    pantry = {identity(normalise(p), table) for p in PANTRY}
    out = []
    for r in recipes:
        by_identity = {}
        for t in sorted(r["known"]):
            by_identity.setdefault(identity(t, table), t)  # one name per identity: « ail » and « gousse d'ail » are one
        if len(by_identity) + len(r["unknown_lines"]) < 3:
            continue
        used = sorted(name for ident, name in by_identity.items() if ident in have)
        missing = sorted(name for ident, name in by_identity.items() if ident not in have | pantry) + [f"« {l} »" for l in r["unknown_lines"]]
        if len(used) >= 2:
            out.append((r["title"], used, missing))
    return sorted(out, key=lambda x: (len(x[2]), -len(x[1]), x[0]))


if __name__ == "__main__":
    recipes = [r for r in json.load(open(path("recipes", "structured.json"))) if r["source"].startswith("Wikilivres")]
    out = []
    for name, fridge in FRIDGES:
        ranked = rank(fridge, recipes)
        out.append(f"\n### Fridge {name}: {', '.join(fridge)} — {len(ranked)} recipes use at least two of them")
        out += [f"  - {t}: uses {', '.join(u)}; missing {', '.join(m) or 'nothing'}" for t, u, m in ranked[:4]]
    text = "\n".join(out) + "\n"
    open(path("recipes", "fridges.txt"), "w").write(text)
    print(text)
