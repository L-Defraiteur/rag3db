"""The products of the demo witness, taken once from the bench's extract of Open Food Facts and Open Prices.

    python3 -I extraire.py <extrait-produits.csv>  →  produits.csv

`produits.csv` is the only file of this fixture that holds third-party data: replace it (and its notice) to change the
source; `generer.py` builds everything else from it. The sixteen products are chosen for the request « céréales sans
gluten à moins de 3 € »: its five true answers, and the traps a demo must foil.
"""
import csv
import sys

# code -> the role of the product in the witness
CHOSEN = {
    # the five true answers: a breakfast cereal, labelled gluten-free, under 3 €
    "3560071016579": "réponse",
    "3564707090773": "réponse",
    "3329483522500": "réponse",
    "5411788047616": "réponse",
    "3421557701504": "réponse",
    # filed in the breakfast aisle, gluten-free and under 3 €, but no cereal
    "3034470003107": "piège du rayon",
    "80861263": "piège du rayon",
    "8445290133403": "piège du rayon",
    # a gluten-free breakfast cereal, at 3 € or more
    "8410076610737": "piège du prix",
    "3760336830586": "piège du prix",
    # a breakfast cereal under 3 €, without the gluten-free label
    "3564706612785": "piège du label",
    "3560071270285": "piège du label",
    # the rest of the shop
    "3564700009796": "autre",
    "4005900998996": "autre",
    "3229820787015": "autre",
    "3560070845408": "autre",
}

COLUMNS = ["code", "role", "famille", "nom", "marques", "quantite_texte", "categories", "labels", "prix"]


def main(source: str) -> None:
    found = {}
    with open(source, encoding="utf-8") as f:
        for row in csv.DictReader(f):
            if row["code"] in CHOSEN and row["code"] not in found:
                found[row["code"]] = row
    missing = [c for c in CHOSEN if c not in found]
    if missing:
        sys.exit(f"absent de l'extrait : {missing}")
    with open("produits.csv", "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(COLUMNS)
        for code, role in CHOSEN.items():
            r = found[code]
            w.writerow([code, role, r["famille"], r["nom"], r["marques"], r["quantite_texte"], r["categories"], r["labels"], f"{float(r['prix_median']):.2f}"])
    print(f"produits.csv : {len(CHOSEN)} produits")


if __name__ == "__main__":
    main(sys.argv[1])
