"""Inside Airbnb: about 2,000 listings of Lyon and Bordeaux, spread over neighbourhoods and room types (rooms are
over-represented for variety). Writes `rentals/listings.csv`. The hosts' photos are never downloaded."""
import duckdb

from common import path

if __name__ == "__main__":
    c = duckdb.connect()
    c.sql(f"""create view l as select 'Lyon' city, * from read_csv('{path('sources', 'airbnb-lyon-listings.csv.gz')}', all_varchar=true)
              union all by name select 'Bordeaux' city, * from read_csv('{path('sources', 'airbnb-bordeaux-listings.csv.gz')}', all_varchar=true)""")
    c.sql("""create table sample as select * from (
               select *, row_number() over (partition by city, neighbourhood_cleansed, room_type order by hash(id)) rank_in_cell,
                      count(*) over (partition by city, neighbourhood_cleansed, room_type) cell_size
               from l) where rank_in_cell <= case when room_type='Entire home/apt' then greatest(3, cell_size*1350/16667) else greatest(4, cell_size*600/4597) end""")
    c.sql(f"copy (select * exclude (rank_in_cell, cell_size) from sample) to '{path('rentals', 'listings.csv')}' (header)")
    for r in c.sql("select city, room_type, count(*) from sample group by all order by all").fetchall():
        print(r)
    print(c.sql("select count(*), count(distinct neighbourhood_cleansed) from sample").fetchall())
