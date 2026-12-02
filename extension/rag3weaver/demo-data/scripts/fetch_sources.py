"""Download the pinned source files into `<data>/sources/` (about 92 MB) and check each one against the SHA-256 of the
study (30 November 2026). A mismatch is reported, not fatal: the source changed, and the extracts will differ."""
import hashlib
import sys

from common import download, path

# name: (url, sha256 of the file the study used)
SOURCES = {
    # Open Prices, the Hugging Face revision of 30 November 2026 (the file changes daily on `main`).
    "open-prices.parquet": ("https://huggingface.co/datasets/openfoodfacts/open-prices/resolve/3104ac0d370421f2f69d548b60234a9f996fd358/prices.parquet",
                            "a263fc5eaff958617ea93a5ba39a686a842bd0fb55b2c5fc09d232496acb0dc8"),
    "airbnb-lyon-listings.csv.gz": ("https://data.insideairbnb.com/france/auvergne-rhone-alpes/lyon/2026-09-17/data/listings.csv.gz",
                                    "13d5173fefd514521e1b42ab7f46940879fc083e9308ba8c0f407691f5e7c7f1"),
    "airbnb-lyon-neighbourhoods.geojson": ("https://data.insideairbnb.com/france/auvergne-rhone-alpes/lyon/2026-09-17/visualisations/neighbourhoods.geojson",
                                           "1b9cac12b10bbc02dba58bd3712844fae2b3a30fbd9d0b53bbfe54e2a07d31a0"),
    "airbnb-bordeaux-listings.csv.gz": ("https://data.insideairbnb.com/france/nouvelle-aquitaine/bordeaux/2026-09-17/data/listings.csv.gz",
                                        "c47ee6464d2ffeaa7fb7cf517946185637bd9fdd9df42bfd0742384c634b8d1c"),
    "airbnb-bordeaux-neighbourhoods.geojson": ("https://data.insideairbnb.com/france/nouvelle-aquitaine/bordeaux/2026-09-17/visualisations/neighbourhoods.geojson",
                                               "5cd13e74342e26405a35231fa007f65619bc891efbf8bd73c5784a39909aeced"),
    # ADEME Car Labelling: the `raw` endpoint serves the current file; the study used the one of 30 November 2026.
    "ademe-car-labelling.csv": ("https://data.ademe.fr/data-fair/api/v1/datasets/ademe-car-labelling/raw",
                                "3e1c25363bebcd910327f617a392fb1bceb9f7a027317a03114d93de70136a0b"),
}


def sha256(p):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


if __name__ == "__main__":
    changed = 0
    for name, (url, expected) in SOURCES.items():
        p = path("sources", name)
        size = download(url, p)
        same = sha256(p) == expected
        changed += not same
        print(f"{name:42s} {size:>12,d} bytes  {'same as the study' if same else 'CHANGED since the study'}")
    if changed:
        print(f"{changed} source(s) changed: the extracts will not be identical to the study's.", file=sys.stderr)
