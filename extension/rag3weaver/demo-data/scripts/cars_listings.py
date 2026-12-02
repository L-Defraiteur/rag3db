"""2,000 made-up but realistic used-car listings on the real specifications of ADEME Car Labelling. Fixed seed: the
file regenerates identically. No vehicle is really for sale. Writes `cars/listings.csv`."""
import collections
import csv
import math
import random

from common import path

CITIES = ["Paris", "Lyon", "Marseille", "Toulouse", "Bordeaux", "Lille", "Nantes", "Strasbourg", "Montpellier", "Rennes",
          "Grenoble", "Dijon", "Angers", "Nîmes", "Clermont-Ferrand", "Le Mans", "Brest", "Tours", "Limoges", "Amiens",
          "Perpignan", "Metz", "Besançon", "Orléans", "Rouen", "Caen", "Nancy", "Avignon", "Pau", "La Rochelle"]
COLOURS = ["blanc", "noir", "gris", "gris foncé", "bleu", "rouge", "argent", "vert", "beige", "orange"]
CONDITIONS = [("très bon état", 0.35, 1.04), ("bon état", 0.4, 1.0), ("état correct", 0.18, 0.92), ("travaux à prévoir", 0.07, 0.78)]
MAX_NEW_PRICE = 450_000  # limited series and hypercars have no ordinary used-car value
MAX_PRICE = 400_000


def num(s):
    return float(s.replace(",", ".")) if s and s.strip() else None


def condition():
    x, acc = random.random(), 0
    for name, p, factor in CONDITIONS:
        acc += p
        if x < acc:
            return name, factor
    return CONDITIONS[-1][0], CONDITIONS[-1][2]


if __name__ == "__main__":
    random.seed(2026)
    rows = list(csv.DictReader(open(path("sources", "ademe-car-labelling.csv"), encoding="utf-8-sig"), delimiter=";"))
    by_make = collections.defaultdict(list)
    for r in rows:
        if num(r["Prix véhicule"]) and num(r["Prix véhicule"]) <= MAX_NEW_PRICE:
            by_make[r["Marque"]].append(r)
    makes = sorted(by_make)
    weights = [math.sqrt(len(by_make[m])) for m in makes]  # so that BMW (37 % of the base) is not a third of the listings
    out = []
    for i in range(2000):
        make = random.choices(makes, weights)[0]
        v = random.choice(by_make[make])
        electric = v["Energie"] == "ELECTRIC"
        hybrid = "ELEC" in v["Energie"] and not electric
        age = min(int(random.expovariate(1 / 4.5)), 14)
        if electric:
            age = min(age, 9)
        if hybrid:
            age = min(age, 8)
        km = int(round(max(500, int(random.gauss(13500 if v["Energie"] != "GAZOLE" else 19000, 4000) * max(age, 0.3))), -2))
        new_price = num(v["Prix véhicule"])
        cond, factor = condition()
        price = min(new_price * 0.82 ** age * (1 - min(km, 250000) / 600000) * factor * random.uniform(0.92, 1.08), MAX_PRICE)
        price = int(round(price / 100) * 100) if price > 5000 else int(round(price / 50) * 50)
        out.append({"listing": f"VO-{i + 1:05d}", "make": make, "model": v["Libellé modèle"], "version": v["Description Commerciale"],
                    "energy": v["Energie"], "gearbox": v["Type de boite"], "body": v["Carrosserie"], "range": v["Gamme"],
                    "fiscal_power": v["Puissance fiscale"], "power_kw": v["Puissance maximale"], "co2_combined_max": v["CO2 vitesse mixte Max"],
                    "year": 2026 - age, "mileage_km": km, "price": price, "new_price_reference": int(new_price), "condition": cond,
                    "colour": random.choice(COLOURS), "city": random.choice(CITIES)})
    with open(path("cars", "listings.csv"), "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=out[0].keys())
        w.writeheader()
        w.writerows(out)
    print(len(out), "listings,", len({o["make"] for o in out}), "makes,", len({(o["make"], o["model"]) for o in out}), "models")
    print("energies", collections.Counter(o["energy"] for o in out).most_common())
    print("price min, median, max", min(o["price"] for o in out), sorted(o["price"] for o in out)[1000], max(o["price"] for o in out))
    print("diesel under 15,000 €", sum(1 for o in out if o["energy"] == "GAZOLE" and o["price"] < 15000))
