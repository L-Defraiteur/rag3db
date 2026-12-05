#!/usr/bin/env python3
"""The mock-ups' guard: run before a docs lot that touches docs/maquettes/.

- **A paragraph placed absolutely** (`<p style="… position: absolute …">`) is the sign of a paste gone astray in the
  design canvas (5 December 2026: two URLs pasted into Matin.dc.html by a wrong click). A component places its blocks
  in its own layout, never a bare paragraph at coordinates.
- **Nothing from a third party**: no stylesheet, script, image or font fetched from another host (5 December 2026:
  the hive's pages loaded their fonts from Google Fonts). Fonts are the local Fontsource files (OFL) beside the pages.

Exit 0 and « VERT » when every page passes; else each fault, and exit 1.
"""
import pathlib
import re
import sys

ICI = pathlib.Path(__file__).resolve().parent
ABSOLU = re.compile(r"<p\b[^>]*style=\"[^\"]*position:\s*absolute", re.I)
TIERS = re.compile(r"<(?:link|script|img|source|iframe)\b[^>]*(?:href|src)=\"(?:https?:)?//", re.I)
POLICE_TIERCE = re.compile(r"url\(\s*['\"]?(?:https?:)?//|@import\s+(?:url\()?['\"]?(?:https?:)?//", re.I)

fautes = []
for page in sorted(ICI.rglob("*.html")):
    texte = page.read_text(encoding="utf-8")
    for n, ligne in enumerate(texte.splitlines(), 1):
        nom = page.relative_to(ICI)
        if ABSOLU.search(ligne):
            fautes.append(f"{nom}:{n} : un <p> en position absolue, hors d'un composant (un collage égaré dans le canevas ?)")
        if TIERS.search(ligne) or POLICE_TIERCE.search(ligne):
            fautes.append(f"{nom}:{n} : une ressource chez un tiers ; servez-la à côté des pages")

for f in fautes:
    print(f)
print("VERT" if not fautes else f"ROUGE : {len(fautes)} faute(s)")
sys.exit(1 if fautes else 0)
