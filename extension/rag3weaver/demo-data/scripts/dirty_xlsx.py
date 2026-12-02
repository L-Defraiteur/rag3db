"""Three « dirty » workbooks, like a real export from a shop, a concierge service and a car dealer, built from the
extracts. Every flaw is drawn with a fixed seed. The `salissures` sheet is the ground truth that judges a normalisation:
each kind is **counted on the cell finally written** (not when it is drawn), the gaps already in the source are listed
apart, and the layout flaws (title row, blank row, TOTAL row) too. The sheets are in French, like the files a French shop
would send. Writes `food/store-export-dirty.xlsx`, `rentals/concierge-dirty.xlsx` and `cars/dealer-stock-dirty.xlsx`."""
import collections
import csv
import datetime
import random

from common import path

DATE_FORMATS = [("jj/mm/aaaa", "%d/%m/%Y"), ("jj/mm/aa", "%d/%m/%y"), ("ISO aaaa-mm-jj", None), ("jj mois aaaa (anglais)", "%d %b %Y"), ("mm/jj/aaaa (américain)", "%m/%d/%Y")]


def fr_number(x, dec=2):
    return f"{x:,.{dec}f}".replace(",", " ").replace(".", ",")


def messy_date(d):
    """(text, format name): drawn among five formats; only the ISO one is clean."""
    name, fmt = random.choice(DATE_FORMATS)
    return (d.isoformat() if fmt is None else d.strftime(fmt)), name


def workbook(dest, title, headers, rows, flaws):
    from openpyxl import Workbook  # imported here: the witness runs the flaw logic without openpyxl
    from openpyxl.styles import Font, PatternFill

    wb = Workbook()
    ws = wb.active
    ws.title = title[:31]
    ws.append([f"Export {title} — généré le 28/11/2026 — ne pas modifier les colonnes"])
    ws.append([])
    ws.append(headers)
    for cell in ws[3]:
        cell.font = Font(bold=True)
        cell.fill = PatternFill("solid", fgColor="FFF2CC")
    for r in rows:
        ws.append(r)
    ws.append([])
    ws.append(["TOTAL", "", "", f"{len(rows)} lignes"])
    s = wb.create_sheet("salissures")
    s.append(["salissure", "lignes touchées", "origine"])
    for (kind, origin), n in flaws.items():
        s.append([kind, n, origin])
    for kind in ["ligne de titre avant les en-têtes", "ligne vide avant les en-têtes", "ligne vide et ligne TOTAL en fin de tableau"]:
        s.append([kind, 1, "mise en page"])
    wb.save(dest)


def store():
    aisles = {"boissons": "BOISSONS", "petit-déjeuner et céréales": "Petit dej", "produits laitiers et fromages": "CREMERIE",
              "viandes, charcuterie et poissons": "Boucherie/Poissonnerie", "plats préparés et surgelés": "SURGELES", "biscuits, chocolat et sucré": "Biscuiterie",
              "apéritif et salé": "Apéro", "fruits et légumes": "F&L", "épicerie (pâtes, conserves, sauces)": "Epicerie salée", "hygiène et beauté": "DPH",
              "animaux": "Animalerie", "maison et autres": "Droguerie"}
    flaws, rows = collections.Counter(), []
    for p in csv.DictReader(open(path("food", "products.csv"))):
        price, name, ean = float(p["price_median"]), p["name"] or "", p["code"]
        if random.random() < 0.3:
            shown = f"{fr_number(price)} €"
        elif random.random() < 0.1:
            shown = f"{fr_number(price)}€"
        else:
            shown = round(price, 2)
        in_name = random.random() < 0.15 and p["quantity_text"]
        if in_name:
            name = f"{name} {p['quantity_text']}".upper()
        if ean.isdigit() and random.random() < 0.2:
            ean = int(ean)
        date, date_format = messy_date(datetime.date.fromisoformat(p["last_record"]))
        row = [ean, name, (p["brands"] or "").split(",")[0], aisles[p["family"]], p["quantity_text"] or "", shown, p["stores"], date]
        blanked = None
        if random.random() < 0.03:
            blanked = random.choice([2, 4, 5])
            row[blanked] = None
        # Counted on the cells as written.
        if isinstance(row[0], int):
            flaws["EAN en nombre (zéros de tête perdus si l'EAN en avait)", "injectée"] += 1
        if in_name:
            flaws["contenance recopiée dans la désignation, en majuscules", "injectée"] += 1
        flaws["rayon abrégé ou renommé (« DPH », « F&L », « Petit dej »…)", "injectée"] += 1
        if isinstance(row[5], str):
            flaws["prix en texte, virgule décimale, « € » séparé" if row[5].endswith(" €") else "prix en texte, virgule décimale, « € » collé", "injectée"] += 1
        if date_format != "ISO aaaa-mm-jj":
            flaws[f"date au format {date_format}", "injectée"] += 1
        source_value = {2: p["brands"], 4: p["quantity_text"], 5: p["price_median"]}
        if blanked is not None and source_value[blanked]:  # a blank drawn on a cell already empty changes nothing: not counted
            flaws[f"cellule vidée : {['EAN', 'Désignation', 'Marque', 'Rayon', 'Contenance', 'Prix TTC'][blanked]}", "injectée"] += 1
        if not p["name"]:
            flaws["désignation absente", "déjà dans la source"] += 1
        if not p["brands"]:
            flaws["marque absente", "déjà dans la source"] += 1
        if not p["quantity_text"]:
            flaws["contenance absente", "déjà dans la source"] += 1
        rows.append(row)
        if random.random() < 0.02:
            rows.append(list(row))
            flaws["ligne en double (copie exacte, juste après)", "injectée"] += 1
    workbook(path("food", "store-export-dirty.xlsx"), "Rayons Magasin Centre",
             ["EAN", "Désignation", "Marque", "Rayon", "Contenance", "Prix TTC", "Nb mag.", "Dernier relevé"], rows, flaws)


def concierge():
    kinds = {"Entire home/apt": ["Logement entier", "Appart entier", "T2/T3 entier"], "Private room": ["Chambre privée", "chambre", "Ch. privée"],
             "Shared room": ["Chambre partagée", "Dortoir"], "Hotel room": ["Chambre d'hôtel", "Hotel"]}
    flaws, rows = collections.Counter(), []
    for a in csv.DictReader(open(path("rentals", "listings.csv"))):
        price = a["price"] or ""
        kind = random.choice(kinds[a["room_type"]])
        area = a["neighbourhood_cleansed"]
        upper = random.random() < 0.2
        if upper:
            area = area.upper()
        date, date_format = messy_date(datetime.date.fromisoformat(a["last_scraped"]))
        row = [f"https://www.airbnb.fr/rooms/{a['id']}", a["city"], area, kind, a["accommodates"], a["bedrooms"] or "", a["bathrooms_text"] or "",
               price, a["minimum_nights"], a["review_scores_rating"] or "", a["license"] or "", date]
        flaws["type de logement traduit, en variantes (« T2/T3 entier », « Ch. privée », « Dortoir »…)", "injectée"] += 1
        if upper and area != a["neighbourhood_cleansed"]:
            flaws["quartier en majuscules", "injectée"] += 1
        if date_format != "ISO aaaa-mm-jj":
            flaws[f"date au format {date_format}", "injectée"] += 1
        if price:
            flaws["prix en dollars, en texte (« $1,234.00 »)", "déjà dans la source"] += 1
        else:
            flaws["prix absent", "déjà dans la source"] += 1
        if a["bathrooms_text"]:
            flaws["salles de bain en texte (« 1.5 shared baths »)", "déjà dans la source"] += 1
        else:
            flaws["salles de bain absentes", "déjà dans la source"] += 1
        if not a["license"]:
            flaws["numéro d'enregistrement absent", "déjà dans la source"] += 1
        rows.append(row)
        if random.random() < 0.02:
            rows.append(list(row))
            flaws["ligne en double (copie exacte, juste après)", "injectée"] += 1
    workbook(path("rentals", "concierge-dirty.xlsx"), "Suivi logements",
             ["Lien annonce", "Ville", "Quartier", "Type", "Voyageurs", "Chambres", "SdB", "Prix/nuit", "Nuits min", "Note", "N° enregistrement", "Relevé le"], rows, flaws)


def dealer():
    makes = {"B.M.W.": ["BMW", "B.M.W.", "Bmw"], "MERCEDES": ["Mercedes", "MERCEDES-BENZ", "Mercedes Benz"], "CITROEN": ["Citroën", "CITROEN", "Citroen"],
             "VOLKSWAGEN": ["VW", "Volkswagen", "VOLKSWAGEN"]}
    energies = {"ESSENCE": ["Essence", "ESS", "essence"], "GAZOLE": ["Diesel", "Gasoil", "GAZOLE", "D"], "ELECTRIC": ["Électrique", "EV", "Elec"],
                "ESS+ELEC HNR": ["Hybride essence", "Hybride", "HEV"], "GAZ+ELEC HNR": ["Hybride diesel", "Hybride"], "ELEC+ESSENC HR": ["Hybride rechargeable", "PHEV"],
                "SUPERETHANOL": ["E85", "Flex fuel", "Superéthanol"], "ESS+G.P.L.": ["GPL", "Bi-carburation GPL"], "ELEC+GAZOLE HR": ["PHEV diesel"]}
    flaws, rows = collections.Counter(), []
    for v in csv.DictReader(open(path("cars", "listings.csv"))):
        make = random.choice(makes.get(v["make"], [v["make"].title(), v["make"]]))
        energy = random.choice(energies[v["energy"]])
        km = int(v["mileage_km"])
        km_shown = random.choice([km, f"{fr_number(km, 0)} km", f"{km // 1000}k km", f"{km} KM"])
        price = int(v["price"])
        net = random.random() < 0.1
        price_shown = f"{fr_number(price / 1.2, 0)} HT" if net else random.choice([price, f"{fr_number(price, 0)} €", f"{price}€ TTC"])
        version = v["version"]
        if random.random() < 0.15:
            version = f"{version} ({v['year']})"
        year_shown = random.choice([v["year"], f"01/{v['year']}", f"MEC {v['year']}"])
        row = [v["listing"], make, v["model"].title(), version, energy, v["gearbox"].lower(), year_shown, km_shown, price_shown, v["condition"], v["colour"], v["city"]]
        if make != v["make"]:
            flaws["marque écrite autrement que dans la base (« BMW », « Bmw », « VW »…)", "injectée"] += 1
        if energy != v["energy"]:  # « GAZOLE » drawn for a GAZOLE car is the source's own word: not a flaw
            flaws["énergie en variantes (« Diesel », « Gasoil », « D », « PHEV »…)", "injectée"] += 1
        if row[2] != v["model"] or row[5] != v["gearbox"]:
            flaws["modèle et boîte de vitesses changés de casse", "injectée"] += 1
        if isinstance(km_shown, str):
            flaws["kilométrage en texte (« 45 300 km », « 45k km », « 45300 KM »)", "injectée"] += 1
        if net:
            flaws["prix hors taxes (« … HT ») parmi des prix TTC", "injectée"] += 1
        elif isinstance(price_shown, str):
            flaws["prix TTC en texte (« 12 300 € », « 12300€ TTC »)", "injectée"] += 1
        if version != v["version"]:
            flaws["année recopiée dans la version", "injectée"] += 1
        if year_shown != v["year"]:
            flaws["année de mise en circulation en texte (« 01/2021 », « MEC 2021 »)", "injectée"] += 1
        rows.append(row)
        if random.random() < 0.02:
            rows.append(list(row))
            flaws["ligne en double (copie exacte, juste après)", "injectée"] += 1
    workbook(path("cars", "dealer-stock-dirty.xlsx"), "Stock VO",
             ["Réf", "Marque", "Modèle", "Version", "Énergie", "BV", "Année/MEC", "Km", "Prix", "État", "Couleur", "Site"], rows, flaws)


if __name__ == "__main__":
    random.seed(42)
    store()
    concierge()
    dealer()
    print("three workbooks written")
