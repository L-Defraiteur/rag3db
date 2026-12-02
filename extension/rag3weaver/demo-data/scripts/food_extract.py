"""Open Food Facts + Open Prices: about 2,000 French products over twelve families, plus the real answers of the demo
queries (`BOOSTS`), from `sources/open-prices.parquet`. Writes `food/products.csv` and `food/price-records.csv`."""
import collections
import sys

import duckdb

from common import path

# (family, SQL condition), in priority order: a product goes to the first family it matches. Family names are data
# (shown on the French demo page), not identifiers.
FAMILIES = [
    ("hygiène et beauté", "product_source='obf'"),
    ("animaux", "product_source='opff'"),
    ("maison et autres", "product_source='opf'"),
    ("boissons", "list_contains(product_categories_tags,'en:beverages')"),
    ("petit-déjeuner et céréales", "list_contains(product_categories_tags,'en:breakfasts')"),
    ("produits laitiers et fromages", "list_contains(product_categories_tags,'en:dairies')"),
    ("viandes, charcuterie et poissons", "list_contains(product_categories_tags,'en:meats-and-their-products') or list_contains(product_categories_tags,'en:seafood')"),
    ("plats préparés et surgelés", "list_contains(product_categories_tags,'en:meals') or list_contains(product_categories_tags,'en:frozen-foods')"),
    ("biscuits, chocolat et sucré", "list_contains(product_categories_tags,'en:sweet-snacks') or list_contains(product_categories_tags,'en:sweet-spreads')"),
    ("apéritif et salé", "list_contains(product_categories_tags,'en:salty-snacks') or list_contains(product_categories_tags,'en:appetizers')"),
    ("fruits et légumes", "list_contains(product_categories_tags,'en:fruits-and-vegetables-based-foods')"),
    ("épicerie (pâtes, conserves, sauces)", "list_contains(product_categories_tags,'en:groceries') or list_contains(product_categories_tags,'en:pastas') or list_contains(product_categories_tags,'en:canned-foods') or list_contains(product_categories_tags,'en:sauces') or list_contains(product_categories_tags,'en:condiments')"),
]
PER_FAMILY, PER_BRAND = 170, 6
# The demo queries (README): their real answers are added so that none falls empty beside its traps. None = all of them.
BOOSTS = {
    "Q1": ("list_contains(cats,'en:breakfast-cereals') and list_contains(labs,'en:no-gluten') and px<3", None),
    "Q2": ("list_contains(cats,'en:yogurts') and ns in ('a','b')", 30),
    "Q3": ("lidl>0 and carrefour>0", 30),
    "Q4": ("list_contains(cats,'en:pastas') and u='g' and qte>0", 30),
    "Q5": ("list_contains(cats,'en:coffees') and list_contains(labs,'en:organic') and u='g' and qte>0 and px/(qte/1000)<15", None),
    "Q6": ("list_contains(cats,'en:dark-chocolates') and list_contains(labs,'en:organic')", 30),
    "Q7": ("list_contains(cats,'en:sodas') and (list_contains(labs,'en:no-added-sugar') or list_contains(cats,'en:diet-sodas') or list_contains(cats,'en:sugar-free-sodas')) and px<2", 30),
    "Q8": ("list_contains(cats,'en:plant-based-milk-alternatives') and list_contains(labs,'en:no-added-sugar')", 30),
}
BASE = "location_osm_address_country_code='FR' and currency='EUR' and product_code is not null and type='PRODUCT'"

if __name__ == "__main__":
    c = duckdb.connect()
    c.sql(f"create view p as select * from '{path('sources', 'open-prices.parquet')}'")
    taken, chosen = set(), []
    for family, cond in FAMILIES:
        rows = c.sql(f"""select product_code, any_value(coalesce(product_brands,'')) b, count(*) n from p where {BASE} and ({cond})
                         group by 1 order by n desc, product_code""").fetchall()
        per_brand, n = collections.Counter(), 0
        for code, brands, _ in rows:
            if code in taken:
                continue
            brand = brands.split(",")[0].strip().lower() or "?"
            if per_brand[brand] >= PER_BRAND:
                continue
            per_brand[brand] += 1
            taken.add(code)
            chosen.append((code, family))
            n += 1
            if n >= PER_FAMILY:
                break
        print(f"{family:40s} {n:4d} products, {len(per_brand)} brands", file=sys.stderr)
    c.sql(f"""create table agg as select product_code code, any_value(product_categories_tags) cats, any_value(product_labels_tags) labs,
              any_value(product_nutriscore_grade) ns, any_value(product_product_quantity) qte, any_value(product_product_quantity_unit) u,
              median(price) px, count(*) n, any_value(product_source) product_source, any_value(product_categories_tags) product_categories_tags,
              count(*) filter (where location_osm_brand ilike '%lidl%') lidl, count(*) filter (where location_osm_brand ilike '%carrefour%') carrefour
              from p where {BASE} group by 1""")
    boosts = []
    for qid, (cond, cap) in BOOSTS.items():
        codes = [r[0] for r in c.sql(f"select code from agg where {cond} order by n desc, code" + (f" limit {cap + 200}" if cap else "")).fetchall()]
        n = 0
        for code in codes:
            if code in taken:
                continue
            family = next((f for f, fc in FAMILIES if c.sql(f"select count(*) from agg where code=? and ({fc})", params=[code]).fetchall()[0][0]),
                          "épicerie (pâtes, conserves, sauces)")
            taken.add(code)
            boosts.append((code, family, qid))
            n += 1
            if cap and n >= cap:
                break
        print(f"boost {qid}: {n} products", file=sys.stderr)
    c.sql("create table chosen(code varchar, family varchar, boost varchar)")
    c.executemany("insert into chosen values (?,?,NULL)", chosen)
    c.executemany("insert into chosen values (?,?,?)", boosts)
    c.sql(f"""copy (select ch.family, ch.boost, p.* from p join chosen ch on ch.code=p.product_code where {BASE})
              to '{path('food', 'price-records.csv')}' (header, delimiter ',')""")
    c.sql(f"""copy (select ch.family, ch.boost, product_code code, any_value(product_product_name) name, any_value(product_brands) brands,
                any_value(product_quantity) quantity_text, any_value(product_product_quantity) quantity, any_value(product_product_quantity_unit) unit,
                any_value(array_to_string(product_categories_tags,'|')) categories, any_value(array_to_string(product_labels_tags,'|')) labels,
                any_value(product_nutriscore_grade) nutriscore, any_value(product_nova_group) nova, any_value(product_image_url) image_url,
                count(*) records, min(price) price_min, median(price) price_median, max(price) price_max, max(date) last_record,
                count(distinct location_id) stores, sum(case when price_is_discounted then 1 else 0 end) discounts,
                array_to_string(list_distinct(list(price_per)),'|') price_per
              from p join chosen ch on ch.code=p.product_code where {BASE} group by 1,2,3) to '{path('food', 'products.csv')}' (header, delimiter ',')""")
    print(len(chosen), "products +", len(boosts), "boosts", file=sys.stderr)
