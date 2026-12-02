"""Three « dirty » workbooks, like a real export from a shop, a concierge service and a car dealer, built from the
extracts. Every flaw is drawn with a fixed seed. The `salissures` sheet is the ground truth that judges a normalisation:
each kind is **counted on the cell finally written** (not when it is drawn), the gaps already in the source are listed
apart, and the layout flaws (title row, blank row, TOTAL row) too. Each kind has a stable key (`clé`, in English), which
`check_dirty_xlsx.py` and a test can hold on to while the French labels stay free to change. The sheets are in French, like the files a French shop
would send. Writes `food/store-export-dirty.xlsx`, `rentals/concierge-dirty.xlsx` and `cars/dealer-stock-dirty.xlsx`."""
import collections
import csv
import datetime
import random
import re

from common import path

# (label, strftime format, key); only the ISO one is clean.
DATE_FORMATS = [("jj/mm/aaaa", "%d/%m/%Y", "date_dd_mm_yyyy"), ("jj/mm/aa", "%d/%m/%y", "date_dd_mm_yy"), ("ISO aaaa-mm-jj", None, None),
                ("jj mois aaaa (anglais)", "%d %b %Y", "date_d_month_yyyy_en"), ("mm/jj/aaaa (américain)", "%m/%d/%Y", "date_mm_dd_yyyy_us")]
# UTF-8 read as Latin-1, as the ADEME source carries it (« CoupÃ© », « SystÃ¨me », « Ã\xa0 »).
MOJIBAKE = re.compile("Ã[\x80-\xbf]|Â[\xa0-\xbf]|â€")
MOJIBAKE_FLAW = ("mojibake", "texte mal encodé (UTF-8 relu en Latin-1 : « Ã© », « Ã¨ »…)", "déjà dans la source")
LAYOUT = [("layout_title_row", "ligne de titre avant les en-têtes"), ("layout_blank_row", "ligne vide avant les en-têtes"),
          ("layout_total_row", "ligne vide et ligne TOTAL en fin de tableau")]


def fr_number(x, dec=2):
    return f"{x:,.{dec}f}".replace(",", " ").replace(".", ",")


def messy_date(d):
    """(text, format label, key or None for ISO): drawn among five formats; only the ISO one is clean."""
    name, fmt, key = random.choice(DATE_FORMATS)
    return (d.isoformat() if fmt is None else d.strftime(fmt)), name, key


def count_mojibake(flaws, row):
    """A row whose text cells carry mojibake, counted once, as a gap of the source (no script writes it)."""
    if any(isinstance(c, str) and MOJIBAKE.search(c) for c in row):
        flaws[MOJIBAKE_FLAW] += 1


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
    s.append(["salissure", "lignes touchées", "origine", "clé"])
    for (key, label, origin), n in flaws.items():
        s.append([label, n, origin, key])
    for key, label in LAYOUT:
        s.append([label, 1, "mise en page", key])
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
        date, date_format, date_key = messy_date(datetime.date.fromisoformat(p["last_record"]))
        row = [ean, name, (p["brands"] or "").split(",")[0], aisles[p["family"]], p["quantity_text"] or "", shown, p["stores"], date]
        blanked = None
        if random.random() < 0.03:
            blanked = random.choice([2, 4, 5])
            row[blanked] = None
        # Counted on the cells as written.
        if isinstance(row[0], int):
            flaws["ean_number", "EAN en nombre (zéros de tête perdus si l'EAN en avait)", "injectée"] += 1
        if in_name:
            flaws["quantity_in_name", "contenance recopiée dans la désignation, en majuscules", "injectée"] += 1
        flaws["aisle_renamed", "rayon abrégé ou renommé (« DPH », « F&L », « Petit dej »…)", "injectée"] += 1
        if isinstance(row[5], str):
            if row[5].endswith(" €"):
                flaws["price_text", "prix en texte, virgule décimale, « € » séparé", "injectée"] += 1
            else:
                flaws["currency_glued", "prix en texte, virgule décimale, « € » collé", "injectée"] += 1
        if date_key:
            flaws[date_key, f"date au format {date_format}", "injectée"] += 1
        source_value = {2: p["brands"], 4: p["quantity_text"], 5: p["price_median"]}
        if blanked is not None and source_value[blanked]:  # a blank drawn on a cell already empty changes nothing: not counted
            key, label = {2: ("blank_brand", "Marque"), 4: ("blank_quantity", "Contenance"), 5: ("blank_price", "Prix TTC")}[blanked]
            flaws[key, f"cellule vidée : {label}", "injectée"] += 1
        if not p["name"]:
            flaws["missing_name", "désignation absente", "déjà dans la source"] += 1
        if not p["brands"]:
            flaws["missing_brand", "marque absente", "déjà dans la source"] += 1
        if not p["quantity_text"]:
            flaws["missing_quantity", "contenance absente", "déjà dans la source"] += 1
        count_mojibake(flaws, row)
        rows.append(row)
        if random.random() < 0.02:
            rows.append(list(row))
            flaws["duplicate_row", "ligne en double (copie exacte, juste après)", "injectée"] += 1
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
        date, date_format, date_key = messy_date(datetime.date.fromisoformat(a["last_scraped"]))
        row = [f"https://www.airbnb.fr/rooms/{a['id']}", a["city"], area, kind, a["accommodates"], a["bedrooms"] or "", a["bathrooms_text"] or "",
               price, a["minimum_nights"], a["review_scores_rating"] or "", a["license"] or "", date]
        flaws["room_type_translated", "type de logement traduit, en variantes (« T2/T3 entier », « Ch. privée », « Dortoir »…)", "injectée"] += 1
        if upper and area != a["neighbourhood_cleansed"]:
            flaws["neighbourhood_upper", "quartier en majuscules", "injectée"] += 1
        if date_key:
            flaws[date_key, f"date au format {date_format}", "injectée"] += 1
        if price:
            flaws["price_dollars_text", "prix en dollars, en texte (« $1,234.00 »)", "déjà dans la source"] += 1
        else:
            flaws["missing_price", "prix absent", "déjà dans la source"] += 1
        if a["bathrooms_text"]:
            flaws["bathrooms_text", "salles de bain en texte (« 1.5 shared baths »)", "déjà dans la source"] += 1
        else:
            flaws["missing_bathrooms", "salles de bain absentes", "déjà dans la source"] += 1
        if not a["license"]:
            flaws["missing_licence", "numéro d'enregistrement absent", "déjà dans la source"] += 1
        count_mojibake(flaws, row)
        rows.append(row)
        if random.random() < 0.02:
            rows.append(list(row))
            flaws["duplicate_row", "ligne en double (copie exacte, juste après)", "injectée"] += 1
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
            flaws["make_variant", "marque écrite autrement que dans la base (« BMW », « Bmw », « VW »…)", "injectée"] += 1
        if energy != v["energy"]:  # « GAZOLE » drawn for a GAZOLE car is the source's own word: not a flaw
            flaws["energy_variant", "énergie en variantes (« Diesel », « Gasoil », « D », « PHEV »…)", "injectée"] += 1
        if row[2] != v["model"] or row[5] != v["gearbox"]:
            flaws["model_gearbox_case", "modèle et boîte de vitesses changés de casse", "injectée"] += 1
        if isinstance(km_shown, str):
            flaws["mileage_text", "kilométrage en texte (« 45 300 km », « 45k km », « 45300 KM »)", "injectée"] += 1
        if net:
            flaws["price_net", "prix hors taxes (« … HT ») parmi des prix TTC", "injectée"] += 1
        elif isinstance(price_shown, str):
            flaws["price_text", "prix TTC en texte (« 12 300 € », « 12300€ TTC »)", "injectée"] += 1
        if version != v["version"]:
            flaws["year_in_version", "année recopiée dans la version", "injectée"] += 1
        if year_shown != v["year"]:
            flaws["registration_year_text", "année de mise en circulation en texte (« 01/2021 », « MEC 2021 »)", "injectée"] += 1
        count_mojibake(flaws, row)
        rows.append(row)
        if random.random() < 0.02:
            rows.append(list(row))
            flaws["duplicate_row", "ligne en double (copie exacte, juste après)", "injectée"] += 1
    workbook(path("cars", "dealer-stock-dirty.xlsx"), "Stock VO",
             ["Réf", "Marque", "Modèle", "Version", "Énergie", "BV", "Année/MEC", "Km", "Prix", "État", "Couleur", "Site"], rows, flaws)


if __name__ == "__main__":
    random.seed(42)
    store()
    concierge()
    dealer()
    print("three workbooks written")
