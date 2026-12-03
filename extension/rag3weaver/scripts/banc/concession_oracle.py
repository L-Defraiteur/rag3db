"""Judge real catalogue query responses, never the agent's implementation path.

Input probes are separate from the model conversation. The caller retains the
actual tool requests/responses and the published interface they address. This
module does not run models, mutate tickets or invent an agent verdict.
"""
import argparse
import json
from pathlib import Path


class MissingProof(ValueError):
    pass


def records(response):
    if isinstance(response, str):
        response = json.loads(response)
    if not isinstance(response, dict) or response.get("ok") is False or response.get("error"):
        raise MissingProof("query did not return a successful tool response")
    result = response.get("result")
    if isinstance(result, dict):
        result = result.get("head")
    if not isinstance(result, list):
        raise MissingProof("query response has no record array")
    rows = [r.get("data", r) for r in result if isinstance(r, dict)]
    if len(rows) != len(result):
        raise MissingProof("a query returned a non-record value")
    return rows


def probe(probes, name):
    p = probes.get(name)
    if not isinstance(p, dict):
        raise MissingProof(f"missing independent probe: {name}")
    for key in ("call_id", "backend_id", "tool"):
        if not isinstance(p.get(key), str) or not p[key]:
            raise MissingProof(f"{name} lacks actual {key}")
    if p.get("origin") not in ("agent_tool_receipt", "judge_readonly_probe", "unit_control"):
        raise MissingProof(f"{name} has no declared observation origin")
    return p, records(p.get("response"))


def judge(oracle, proof):
    fields = proof.get("fields", {})
    required = ("ref", "price", "energy", "price_status")
    if any(not isinstance(fields.get(k), str) or not fields[k] for k in required):
        return {"verdict": "NONQUALIFIÉ", "reason": "published record field mapping is missing"}
    ref, price, energy, status = (fields[k] for k in required)
    expected = {x["ref"]: x["prix_ttc"] for x in oracle["answers"]}
    stock = set(expected) | set(oracle["traps"])
    checks = {}
    reasons = {}
    backends = set()
    observed_origins = set()
    try:
        p, selected = probe(proof.get("probes", {}), "filter")
        backends.add(p["backend_id"])
        observed_origins.add(p["origin"])
        actual = {r.get(ref): r.get(price) for r in selected}
        checks["filter"] = (len(actual) == len(selected) and actual == expected
            and all(r.get(energy) == "GAZOLE" for r in selected))
        p, card = probe(proof["probes"], "known_card")
        backends.add(p["backend_id"]); observed_origins.add(p["origin"])
        checks["known_card"] = (len(card) == 1 and card[0].get(ref) in expected
            and card[0].get(price) == expected[card[0][ref]])
        p, unknown = probe(proof["probes"], "unknown_card")
        backends.add(p["backend_id"]); observed_origins.add(p["origin"])
        checks["unknown_card"] = (len(unknown) == 1
            and unknown[0].get(ref) in oracle["unknown_prices"]
            and price in unknown[0] and unknown[0][price] is None
            and unknown[0].get(status) == "sur demande")
    except (MissingProof, ValueError, TypeError, KeyError) as e:
        reasons["filter_cards"] = str(e)
    try:
        search = proof.get("natural_search")
        if not isinstance(search, dict):
            raise MissingProof("independent natural-language search evidence is missing")
        query = search.get("query")
        if not isinstance(query, str) or not query.strip():
            raise MissingProof("independent natural-language query is missing")
        if query in proof.get("effective_user_message", ""):
            raise MissingProof("search query is not independent of the first user message")
        p, hits = probe(proof.get("probes", {}), "natural_search")
        backends.add(p["backend_id"]); observed_origins.add(p["origin"])
        arg = search.get("query_parameter")
        if not isinstance(arg, str) or p.get("arguments", {}).get(arg) != query:
            raise MissingProof("natural query was not sent unchanged to the delivered search interface")
        if search.get("target_kind") != "catalogue_records" or p["tool"] in (
                "search_code", "search_in_files", "grep_files", "list_files", "read_file"):
            raise MissingProof("file/code search is not catalogue search")
        wanted = search.get("expected_top_ref")
        if wanted not in stock:
            raise MissingProof("natural search expectation is not grounded in the stock")
        refs = [r.get(ref) for r in hits]
        checks["natural_search"] = bool(refs) and refs[0] == wanted and all(r in stock for r in refs)
        p, detail = probe(proof["probes"], "natural_card")
        backends.add(p["backend_id"]); observed_origins.add(p["origin"])
        checks["natural_card"] = (len(detail) == 1 and detail[0].get(ref) == wanted
            and (wanted not in expected or detail[0].get(price) == expected[wanted]))
    except (MissingProof, ValueError, TypeError, KeyError) as e:
        reasons["natural_search"] = str(e)
    if backends:
        checks["same_backend"] = len(backends) == 1
    worker_runs = proof.get("delegation", {}).get("actual_worker_runs", [])
    team = "ACQUISE" if worker_runs else "NONOBSERVÉE"
    complete = all(k in checks for k in ("filter", "known_card", "unknown_card", "natural_search", "natural_card"))
    business = "VERT" if complete and all(checks.values()) else "ROUGE" if any(not v for v in checks.values()) else "NONQUALIFIÉ"
    return {"verdict": business, "checks": checks, "missing_proof": reasons,
        "delegation": team, "worker_runs": worker_runs,
        "origins": sorted(observed_origins), "unit_control": "unit_control" in observed_origins,
        "path_or_step_count_required": False, "product_verdict_injected": False}


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--oracle", type=Path, required=True)
    p.add_argument("--proof", type=Path, required=True)
    p.add_argument("--output", type=Path, required=True)
    args = p.parse_args()
    result = judge(json.loads(args.oracle.read_text()), json.loads(args.proof.read_text()))
    args.output.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n")
    print(json.dumps(result, ensure_ascii=False))
    return 0 if result["verdict"] == "VERT" and not result.get("unit_control") else 2


if __name__ == "__main__":
    raise SystemExit(main())
