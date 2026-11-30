#!/usr/bin/env python3
"""**Les thèmes dérivés de ruche** (Lucie, 30 novembre 2026 : « les autres thèmes en dérivent par les mêmes écarts »).

Pour chaque jeton couleur du bloc `ide` de `ruche`, son écart à la couleur principale de `ruche` (`principale`), en
HSV : la teinte décalée du même angle, la saturation et la luminosité dans le même rapport. En rapport plutôt qu'en
différence : un fond garde la même part de la luminosité principale, si bien qu'il reste sombre sous une couleur vive
(en différence, le fond de foret passait à #4e402a et celui de daemon au magenta #5d0348). Un autre thème ne déclare que sa `principale` : l'hôte, au chargement,
lui donne ses jetons en appliquant ces écarts à sa couleur, et l'IDE comme le terminal lisent le même résultat. Les
jetons qui ne sont pas des couleurs (le rayon, les polices) sont repris tels quels.

Ce script écrit `templates/theme-derivation.json` depuis `ruche.json`, seul rédacteur de la table.

Usage :
    scripts/themes_derivation.py            réécrit la table
    scripts/themes_derivation.py --check    rougit si la table diffère de ce que le script écrirait, ou si ruche ne se
                                            redonne pas lui-même au pixel près
"""
import colorsys
import json
import os
import sys

ICI = os.path.dirname(os.path.abspath(__file__))
THEMES = os.path.join(ICI, "..", "templates", "themes")
# Hors de templates/themes/, comme theme-roles.json : l'hôte prend tout *.json de ce dossier pour un thème.
TABLE = os.path.join(ICI, "..", "templates", "theme-derivation.json")


def hsv(hexa):
    r, g, b = (int(hexa[i:i + 2], 16) / 255 for i in (1, 3, 5))
    return colorsys.rgb_to_hsv(r, g, b)


def hexa(h, s, v):
    r, g, b = colorsys.hsv_to_rgb(h % 1.0, min(1.0, max(0.0, s)), min(1.0, max(0.0, v)))
    return "#" + "".join(f"{round(c * 255):02x}" for c in (r, g, b))


def deriver(principale, table):
    """Les jetons d'un thème depuis sa couleur principale : la même règle que l'hôte (src/theme_derivation.rs)."""
    h0, s0, v0 = hsv(principale)
    ide = {k: hexa(h0 + d["h"], s0 * d["s"], v0 * d["v"]) for k, d in table["deltas"].items()}
    ide.update(table["copied"])
    return ide


def table_de(ruche):
    ide = ruche["ide"]
    h0, s0, v0 = hsv(ruche["principale"])
    deltas, copied = {}, {}
    for k, v in ide.items():
        if k == "_":
            continue
        if isinstance(v, str) and v.startswith("#") and len(v) == 7:
            h, s, val = hsv(v)
            deltas[k] = {"h": h - h0, "s": s / s0, "v": val / v0}
        else:
            copied[k] = v
    return {
        "_": "Les écarts de chaque jeton couleur de ruche à sa couleur principale, en HSV : `h` s'ajoute à la teinte "
             "(en tours), `s` et `v` multiplient la saturation et la luminosité. Écrits par scripts/themes_derivation.py : "
             "ne pas éditer à la main. Un thème qui ne déclare que sa `principale` reçoit ses jetons en appliquant ces "
             "écarts à sa couleur ; `copied` est repris tel quel.",
        "from": "ruche",
        "principal": ruche["principale"],
        "deltas": deltas,
        "copied": copied,
    }


def texte(t):
    return json.dumps(t, ensure_ascii=False, indent=2) + "\n"


def principal(verifier):
    ruche = json.load(open(os.path.join(THEMES, "ruche.json"), encoding="utf-8"))
    table = table_de(ruche)
    attendu = {k: v for k, v in ruche["ide"].items() if k != "_"}
    redonne = deriver(ruche["principale"], table)
    if redonne != attendu:
        ecarts = {k: (attendu.get(k), redonne.get(k)) for k in attendu if attendu.get(k) != redonne.get(k)}
        print(f"ROUGE : ruche ne se redonne pas lui-même : {ecarts}")
        return 1
    if verifier:
        actuel = open(TABLE, encoding="utf-8").read() if os.path.exists(TABLE) else ""
        if actuel != texte(table):
            print("ROUGE : theme-derivation.json diffère de ce que ruche donne ; lancer scripts/themes_derivation.py")
            return 1
        print("VERT : la table est celle de ruche, et ruche se redonne lui-même au pixel près")
        return 0
    open(TABLE, "w", encoding="utf-8").write(texte(table))
    print("écrit : theme-derivation.json")
    return 0


if __name__ == "__main__":
    sys.exit(principal("--check" in sys.argv[1:]))
