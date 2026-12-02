"""The expected answers of the demo queries (README), with their traps, computed on `food/products.csv`;
written to `food/expected-queries.txt`."""
import duckdb

from common import path

TRUE_AND_TRAPS = [
    ("Q1 gluten-free breakfast cereals under 3 €", "list_contains(cats,'en:breakfast-cereals') and list_contains(labs,'en:no-gluten') and price_median<3",
     "family='petit-déjeuner et céréales' and list_contains(labs,'en:no-gluten') and price_median<3", "price_median"),
    ("Q2 yoghurts with a Nutri-Score A or B", "list_contains(cats,'en:yogurts') and nutriscore in ('a','b')", "list_contains(cats,'en:yogurts') and nutriscore in ('c','d','e')", "price_median"),
    ("Q4 pasta, the cheapest per kilo", "list_contains(cats,'en:pastas') and unit='g' and qte>0", None, "price_median/(qte/1000)"),
    ("Q5 organic coffee under 15 €/kg", "list_contains(cats,'en:coffees') and list_contains(labs,'en:organic') and unit='g' and qte>0 and price_median/(qte/1000)<15",
     "list_contains(cats,'en:coffees') and list_contains(labs,'en:organic') and price_median<6", "price_median/(qte/1000)"),
    ("Q6 organic dark chocolate", "list_contains(cats,'en:dark-chocolates') and list_contains(labs,'en:organic')",
     "list_contains(cats,'en:dark-chocolates') and not list_contains(labs,'en:organic') and name ilike '%bio%'", "price_median"),
    ("Q7 sugar-free sodas under 2 €", "list_contains(cats,'en:sodas') and (list_contains(labs,'en:no-added-sugar') or list_contains(cats,'en:diet-sodas') or list_contains(cats,'en:sugar-free-sodas')) and price_median<2",
     "list_contains(cats,'en:sodas') and price_median<2", "price_median"),
    ("Q8 plant-based milk without added sugar", "list_contains(cats,'en:plant-based-milk-alternatives') and list_contains(labs,'en:no-added-sugar')",
     "list_contains(cats,'en:plant-based-milk-alternatives')", "price_median"),
]

if __name__ == "__main__":
    c = duckdb.connect()
    c.sql(f"""create view pr as select *, string_split(categories,'|') cats, string_split(coalesce(labels,''),'|') labs, try_cast(quantity as double) qte
              from read_csv('{path('food', 'products.csv')}')""")
    c.sql(f"create view rec as select * from read_csv('{path('food', 'price-records.csv')}')")
    out = []
    for title, true, trap, order in TRUE_AND_TRAPS:
        n = c.sql(f"select count(*) from pr where {true}").fetchall()[0][0]
        out.append(f"\n### {title}: {n} true answers")
        out += [f"  - {r[0]} ({r[1]}), {r[2]} €, {r[3]}" for r in c.sql(f"select name, brands, price_median, quantity_text from pr where {true} order by {order} limit 5").fetchall()]
        if trap:
            traps = c.sql(f"select name, brands, price_median from pr where ({trap}) and not ({true}) order by price_median").fetchall()
            out.append(f"  traps ({len(traps)}): " + "; ".join(f"{r[0]} ({r[1]}, {r[2]} €)" for r in traps[:4]))
    lidl, carrefour = "location_osm_brand ilike '%lidl%'", "location_osm_brand ilike '%carrefour%'"
    n = c.sql(f"select count(*) from (select product_code from rec group by 1 having count(*) filter (where {lidl})>0 and count(*) filter (where {carrefour})>0)").fetchall()[0][0]
    out.append(f"\n### Q3 the same product at Lidl and at Carrefour: {n} products; the largest gaps")
    out += [f"  - {r[0]} ({r[1]}): Lidl {r[2]} €, Carrefour {r[3]} €" for r in c.sql(f"""select name, brands, min(r.price) filter (where r.{lidl}) l,
            min(r.price) filter (where r.{carrefour}) c from pr join rec r on r.product_code=pr.code group by 1,2 having l is not null and c is not null
            order by abs(l-c) desc limit 5""").fetchall()]
    text = "\n".join(out) + "\n"
    open(path("food", "expected-queries.txt"), "w").write(text)
    print(text)
