"""One SPARQL query to Wikidata (CC0): the foods that carry an Open Food Facts category ID (P1821), with their French and
English labels and aliases. Writes `wikidata/foods-with-off-category.json`."""
import json
import urllib.parse

from common import get, path

QUERY = """SELECT ?item ?off
 (SAMPLE(?lfr) AS ?label_fr) (SAMPLE(?len) AS ?label_en)
 (GROUP_CONCAT(DISTINCT ?afr; separator="|") AS ?alias_fr) (GROUP_CONCAT(DISTINCT ?aen; separator="|") AS ?alias_en)
WHERE {
  ?item wdt:P1821 ?off .
  OPTIONAL { ?item rdfs:label ?lfr FILTER(lang(?lfr)="fr") }
  OPTIONAL { ?item rdfs:label ?len FILTER(lang(?len)="en") }
  OPTIONAL { ?item skos:altLabel ?afr FILTER(lang(?afr)="fr") }
  OPTIONAL { ?item skos:altLabel ?aen FILTER(lang(?aen)="en") }
} GROUP BY ?item ?off"""

if __name__ == "__main__":
    data = json.loads(get("https://query.wikidata.org/sparql?" + urllib.parse.urlencode({"query": QUERY, "format": "json"}),
                          timeout=120, retries=5, accept="application/sparql-results+json"))
    rows = [{k: v["value"] for k, v in b.items()} for b in data["results"]["bindings"]]
    json.dump(rows, open(path("wikidata", "foods-with-off-category.json"), "w"), ensure_ascii=False, indent=0)
    print(len(rows), "foods;", sum(1 for r in rows if r.get("label_fr")), "with a French label;", sum(1 for r in rows if r.get("alias_fr")), "with French aliases")
