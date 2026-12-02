"""What `rentals/listings.csv` asks of a normaliser, and how consistent it is; the photos are checked by HEAD only.
Written to `rentals/measures.txt`."""
import collections
import json

import duckdb

from common import check_images, path

MEASURES = [
    ("listings", "select count(*) from e"),
    ("price missing", "select count(*) from e where price is null or price = ''"),
    ("price shapes", "select regexp_replace(price, '[0-9]', '9', 'g') f, count(*) from e where price is not null group by 1 order by 2 desc limit 6"),
    ("price per night: min, median, p95, max", "select min(px), quantile_cont(px, 0.5), quantile_cont(px, 0.95), max(px) from e where px is not null"),
    ("bathrooms (text)", "select bathrooms_text, count(*) from e group by 1 order by 2 desc limit 12"),
    ("licence shapes", "select regexp_replace(coalesce(license, '∅'), '[0-9]', '9', 'g') f, count(*) from e group by 1 order by 2 desc limit 8"),
    ("minimum nights > 30", "select count(*) from e where try_cast(minimum_nights as int) > 30"),
    ("never reviewed", "select count(*) from e where review_scores_rating is null"),
    ("hosts with several listings", "select count(*) from (select host_id from e group by 1 having count(*) > 1)"),
    ("duplicate titles", "select count(*) from (select name from e group by 1 having count(*) > 1)"),
    ("duplicate coordinates", "select count(*) from (select latitude, longitude from e group by all having count(*) > 1)"),
]

if __name__ == "__main__":
    c = duckdb.connect()
    c.sql(f"""create view e as select *, try_cast(replace(replace(price, '$', ''), ',', '') as double) px
              from read_csv('{path('rentals', 'listings.csv')}', all_varchar=true)""")
    out = [f"{name}: {c.sql(sql).fetchall()}" for name, sql in MEASURES]
    amenities = collections.Counter()
    for (a,) in c.sql("select amenities from e").fetchall():
        try:
            amenities.update(json.loads(a))
        except Exception:
            pass
    out += [f"distinct amenities: {len(amenities)}; most frequent {amenities.most_common(8)}",
            f"parking variants: {len([k for k in amenities if 'parking' in k.lower()])}"]
    status = check_images(c.sql("select id, picture_url from e").fetchall(), head_only=True)
    out.append(f"photos (HEAD only, nothing downloaded): {dict(collections.Counter(status.values()))}")
    text = "\n".join(out) + "\n"
    open(path("rentals", "measures.txt"), "w").write(text)
    print(text)
