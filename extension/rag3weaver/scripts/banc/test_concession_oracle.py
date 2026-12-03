"""Pure judge controls; these stub responses never qualify an agent or product."""
import copy
import json
import unittest
from pathlib import Path
from concession_oracle import judge

ORACLE = json.loads((Path(__file__).resolve().parents[2] / "tests/fixtures/demo-concession/attendu-sur-demande.json").read_text())
QUERY = "Je cherche une Citroën C4 de couleur gris foncé."


def control():
    selected = [dict(x, energie="GAZOLE") for x in ORACLE["answers"]]
    target = next(x for x in selected if x["ref"] == "VO-00072")
    def p(name, rows, args=None):
        return {"call_id": name, "backend_id": "unit-only", "tool": "published_" + name,
            "origin": "unit_control", "arguments": args or {}, "response": {"result": [{"data": r} for r in rows]}}
    return {"fields": {"ref": "ref", "price": "prix_ttc", "energy": "energie", "price_status": "prix_statut"},
        "effective_user_message": "Goal only, without the hidden customer query.",
        "natural_search": {"query": QUERY, "query_parameter": "text", "target_kind": "catalogue_records", "expected_top_ref": "VO-00072"},
        "probes": {"filter": p("filter", selected), "known_card": p("known_card", [target]),
            "unknown_card": p("unknown_card", [{"ref": "VO-SUR-DEMANDE", "prix_ttc": None, "prix_statut": "sur demande"}]),
            "natural_search": p("natural_search", [target], {"text": QUERY}), "natural_card": p("natural_card", [target])}}


class OracleControls(unittest.TestCase):
    def test_correct_without_detour_or_delegation_has_separate_verdicts(self):
        r = judge(ORACLE, control())
        self.assertEqual(r["verdict"], "VERT")
        self.assertEqual(r["delegation"], "NONOBSERVÉE")
        self.assertTrue(r["unit_control"])
    def test_order_and_unrelated_steps_do_not_define_correctness(self):
        p = control(); p["probes"] = dict(reversed(list(p["probes"].items())))
        p["irrelevant_trace"] = ["any correct shorter path"]
        self.assertEqual(judge(ORACLE, p)["verdict"], "VERT")
    def test_wrong_ttc_is_red(self):
        p = control(); p["probes"]["filter"]["response"]["result"][0]["data"]["prix_ttc"] += 1
        self.assertEqual(judge(ORACLE, p)["verdict"], "ROUGE")
    def test_unknown_zero_is_not_unknown_price(self):
        p = control(); p["probes"]["unknown_card"]["response"]["result"][0]["data"]["prix_ttc"] = 0
        self.assertEqual(judge(ORACLE, p)["verdict"], "ROUGE")
    def test_filter_and_cards_alone_do_not_qualify_natural_search(self):
        p = control(); del p["probes"]["natural_search"]
        self.assertEqual(judge(ORACLE, p)["verdict"], "NONQUALIFIÉ")
    def test_explicit_missing_search_and_no_receipts_are_unqualified(self):
        p = control(); p["natural_search"] = None
        self.assertEqual(judge(ORACLE, p)["verdict"], "NONQUALIFIÉ")
        p = control(); p["probes"] = {}; p["natural_search"] = None
        self.assertEqual(judge(ORACLE, p)["verdict"], "NONQUALIFIÉ")
    def test_code_search_is_not_catalogue_search(self):
        p = control(); p["probes"]["natural_search"]["tool"] = "search_code"
        self.assertEqual(judge(ORACLE, p)["verdict"], "NONQUALIFIÉ")
    def test_natural_query_must_reach_the_interface_unchanged(self):
        p = control(); p["probes"]["natural_search"]["arguments"] = {"filter": {"marque": "CITROEN"}}
        self.assertEqual(judge(ORACLE, p)["verdict"], "NONQUALIFIÉ")
    def test_wrong_reference_or_other_backend_is_red(self):
        p = control(); p["probes"]["natural_search"]["response"]["result"][0]["data"]["ref"] = "VO-00018"
        self.assertEqual(judge(ORACLE, p)["verdict"], "ROUGE")
        p = control(); p["probes"]["natural_card"]["backend_id"] = "neighbour"
        self.assertEqual(judge(ORACLE, p)["verdict"], "ROUGE")

if __name__ == "__main__":
    unittest.main()
