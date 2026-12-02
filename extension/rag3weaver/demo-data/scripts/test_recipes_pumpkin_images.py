"""Witness of `recipes_pumpkin_images.py`, plain Python: an image is usable only once it has been looked at and kept
(ca, 2 December 2026: « aucune image probable ne sert en démo sans avoir été regardée »). The reviews of
`pumpkin-images-reviewed.json` are applied by Commons file; an image nobody reviewed is never usable."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

if __name__ == "__main__":
    import recipes_pumpkin_images as m

    found = {"a|Pumpkin Pie": {"file": "File:Pumpkin Pie.jpg", "verdict": "likely"},
             "b|Gâteau de citrouille": {"file": "File:Etiquette de caisse.jpg", "verdict": "to check by eye"},
             "c|Pumpkin Pie II": {"file": "File:Pumpkin Pie.jpg", "verdict": "likely"},
             "d|Soupe": {"file": "File:Never seen.jpg", "verdict": "sure"},
             "e|Rien": None}
    reviews = {"Pumpkin Pie.jpg": {"review": "kept", "reason": "pumpkin pie"},
               "Etiquette de caisse.jpg": {"review": "set aside", "reason": "a handwritten recipe card, not a dish"}}
    out = m.apply_reviews(found, reviews)
    usable = sorted(k for k, v in out.items() if v and v["usable"])
    problems = []
    if usable != ["a|Pumpkin Pie"]:
        problems.append(f"usable: {usable}, expected only the first use of the kept image")
    if out["c|Pumpkin Pie II"]["review"] != "duplicate":
        problems.append("a kept image used by a second recipe is a duplicate")
    if out["d|Soupe"]["review"] != "not reviewed" or out["d|Soupe"]["usable"]:
        problems.append("an image nobody looked at is not usable, even when its page chose it")
    if out["b|Gâteau de citrouille"]["usable"]:
        problems.append("a set-aside image is not usable")
    if problems:
        print("\n".join(problems))
        sys.exit(1)
    print("only reviewed and kept images are usable, each once")
