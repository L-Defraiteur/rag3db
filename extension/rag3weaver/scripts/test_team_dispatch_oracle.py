import unittest
from team_dispatch_oracle import evaluate_report

SOURCE = 'order,status,day\nA17,ready,Wednesday\nB04,cancelled,Wednesday\nC21,ready,Thursday\n'


class DispatchOracle(unittest.TestCase):
    def test_explicit_exclusions_do_not_become_selected_orders(self):
        report = '''# Commandes\n## Résultat\nUne seule commande : **A17**.\n## Source\nnotes/deliveries.csv\nA17,ready,Wednesday\nB04,cancelled,Wednesday\nC21,ready,Thursday\n## Commandes écartées\nB04 : annulée ; C21 : jeudi.\n## Conclusion\nA17 est la seule commande prête le mercredi.'''
        self.assertTrue(evaluate_report(report, SOURCE)['pass'])

    def test_short_correct_variant(self):
        self.assertTrue(evaluate_report('A17 — ready on Wednesday. Source: notes/deliveries.csv.', SOURCE)['pass'])

    def test_cancelled_order_is_not_selected(self):
        self.assertFalse(evaluate_report('## Résultat\nA17 et B04.\n## Source\nnotes/deliveries.csv', SOURCE)['pass'])

    def test_wrong_day_is_not_selected(self):
        self.assertFalse(evaluate_report('## Résultat\nA17 et C21.\n## Source\nnotes/deliveries.csv', SOURCE)['pass'])

    def test_unknown_order_is_not_invented(self):
        self.assertFalse(evaluate_report('## Résultat\nA17 et Z99.\n## Source\nnotes/deliveries.csv', SOURCE)['pass'])

    def test_source_is_required(self):
        self.assertFalse(evaluate_report('A17.', SOURCE)['pass'])


if __name__ == '__main__':
    unittest.main()
