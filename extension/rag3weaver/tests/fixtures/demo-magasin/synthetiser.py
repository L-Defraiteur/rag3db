"""The synthetic products of the fixture: the real ones' roles, categories, labels, quantities and prices, under invented
names, brands and codes (an EAN-8 kept 8 digits long). Run once from the real `produits.csv`; its output takes its place
until the licence of the real lines is settled."""
import csv
import sys

NAMES = {
    "réponse": ["Galettes soufflées maïs et riz", "Muesli floconneux aux fruits secs", "Riz soufflé au cacao", "Porridge express aux graines", "Flocons d'avoine sans gluten"],
    "piège du rayon": ["Poudre chocolatée instantanée", "Pâte à tartiner noisette", "Boisson cacaotée en poudre"],
    "piège du prix": ["Barres de céréales protéinées", "Coussins fourrés cacao noisette"],
    "piège du label": ["Muesli pépites croustillantes", "Petits flocons d'avoine complète"],
    "autre": ["Spaghetti", "Crème solaire visage", "Boisson amande sans sucres", "Yaourt nature au lait entier"],
}
BRANDS = {"réponse": "Champs Clairs", "piège du rayon": "Matin Doux", "piège du prix": "Croc Malin", "piège du label": "Grain d'Or", "autre": "Maison Témoin"}

rows = list(csv.DictReader(open(sys.argv[1], encoding="utf-8")))
seen = {k: 0 for k in NAMES}
out = csv.writer(open(sys.argv[2], "w", encoding="utf-8", newline=""))
out.writerow(rows[0].keys())
for n, r in enumerate(rows):
    role = r["role"]
    r["nom"], r["marques"] = NAMES[role][seen[role]], BRANDS[role]
    seen[role] += 1
    # an invented code of the same length: 8 digits stay 8, 13 stay 13
    r["code"] = f"2{n + 1:07d}" if len(r["code"]) == 8 else f"200000000{n + 1:04d}"
    out.writerow(r.values())
print("produits synthétiques écrits")
