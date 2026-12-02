"""Witness of `recipes_fridges.py`, plain Python, on synthetic recipes in the shape of `recipes/structured.json`
(2 December 2026, the rules banc's fridge witness applies):
- one table, `ingredient-synonyms.json`: a fridge term covers a recipe line when both share an Open Food Facts
  category, else when their normalised forms are equal;
- normalisation: fold (lower case, « œ », accents), then singular word by word, tags and lines alike;
- the longest expression first: « pommes de terre » is not also « pomme »;
- the pantry is never missing;
- ingredients are counted by identity (« ail » and « gousse d'ail » are one), and a line where nothing is recognised is
  missing under its own text (a pizza with an unknown gorgonzola does not « miss nothing »);
- « pâtes » keeps its plural (the table's `keep_plural`): a pizza dough is not pasta;
- ranking: missing ascending, then used descending, then title ascending; at least 3 ingredients, at least 2 used."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))


def recipe(title, *lines):
    return {"source": "Wikilivres (fr)", "title": title, "ingredient_lines": list(lines)}


if __name__ == "__main__":
    import recipes_fridges as m

    recipes = [
        recipe("Gratin dauphinois", "1 kg de {{i|pommes de terre}}", "20 cl de crème fraîche", "100 g de gruyère râpé", "sel, poivre"),
        recipe("Compote", "4 pommes", "50 g de sucre", "un peu d'eau"),
        recipe("Potage", "3 pommes de terre", "2 poireaux", "1l d'eau", "crème fraîche"),
        recipe("Omelette aux courgettes", "4 œufs", "2 courgettes", "1 oignon", "huile d'olive"),
        recipe("Courgettes farcies", "4 courgettes", "200 g de riz", "1 oignon", "2 tomates", "sel"),
        recipe("Riz aux œufs", "300 g de riz", "3 œufs", "1 oignon"),
        recipe("Salade", "1 salade", "vinaigre", "huile"),
        recipe("Pizza", "1 pâte à pizza", "2 tomates", "1 gousse d'ail", "ail", "150 g de gorgonzola"),
        recipe("Spaghettis à l'ail", "400 g de pâtes", "3 gousses d'ail", "1 oignon"),
    ]
    problems = []
    known = {r["title"]: r for r in m.recognise(recipes)}
    if "pomme" in known["Gratin dauphinois"]["known"]:
        problems.append(f"« pommes de terre » also read as « pomme »: {sorted(known['Gratin dauphinois']['known'])}")
    if "pomme de terre" not in known["Gratin dauphinois"]["known"]:
        problems.append(f"the tag « pommes de terre » is not « pomme de terre »: {sorted(known['Gratin dauphinois']['known'])}")
    ranked = m.rank(["pommes de terre", "crème fraîche", "fromage"], recipes)
    if not ranked or ranked[0][0] != "Gratin dauphinois" or ranked[0][2]:
        problems.append(f"gruyère is a cheese (one category with « fromage »): the gratin misses nothing; got {ranked[:2]}")
    ranked = m.rank(["œufs", "courgette", "riz"], recipes)
    titles = [t for t, _, _ in ranked]
    # Omelette and Riz aux œufs both use 2 and miss the onion: the title decides; the stuffed courgettes miss 2.
    expected = ["Omelette aux courgettes", "Riz aux œufs", "Courgettes farcies"]
    if titles != expected:
        problems.append(f"ranking by missing, then used, then title: {ranked} instead of {expected}")
    if any("huile" in miss or "sel" in miss or "eau" in miss for _, _, miss in ranked):
        problems.append(f"the pantry is never missing: {ranked}")
    ranked = {t: (u, miss) for t, u, miss in m.rank(["pâtes", "tomates", "ail", "oignon"], recipes)}
    if "Pizza" in ranked and not any("gorgonzola" in x for x in ranked["Pizza"][1]):
        problems.append(f"the unknown gorgonzola line is missing: {ranked['Pizza']}")
    if "Pizza" in ranked and any(u.startswith("pate") for u in ranked["Pizza"][0]):
        problems.append(f"a pizza dough is not pasta: {ranked['Pizza']}")
    if "Pizza" in ranked and {"ail", "gousse d'ail"} <= set(ranked["Pizza"][0]):
        problems.append(f"« ail » and « gousse d'ail » are one ingredient: {ranked['Pizza']}")
    if "Spaghettis à l'ail" not in ranked or len(ranked["Spaghettis à l'ail"][0]) != 3:
        problems.append(f"pâtes, ail (once, with its clove) and oignon: 3 used: {ranked.get(chr(83) + 'paghettis à l' + chr(39) + 'ail')}")
    potage = {t: miss for t, _, miss in m.rank(["pommes de terre", "poireau"], recipes)}.get("Potage")
    if potage is None or any("eau" in x for x in potage):
        problems.append(f"« 1l d'eau » is water, in the pantry, never missing: {potage}")
    if problems:
        print("\n".join(problems))
        sys.exit(1)
    print("the fridge rules hold")
