"""The concession's pieces are generated; the judge's oracle never goes to an agent."""
import csv
import hashlib
import importlib.util
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

import openpyxl

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('dealer_generator', HERE / 'generer.py')
generator = importlib.util.module_from_spec(spec)
spec.loader.exec_module(generator)


class OnRequestFixture(unittest.TestCase):
    def test_an_on_request_price_stays_unknown_in_the_sheet(self):
        with (HERE / 'annonces.csv').open() as f:
            listing = next(csv.DictReader(f))
        dirt = dict(generator.DIRT[listing['ref']], price='on_request')
        cells, kinds = generator.line(listing, dirt)
        self.assertEqual(cells[8], 'sur demande', 'unknown is neither a zero nor a fabricated numeric price')
        self.assertIn('price_on_request', kinds)

    def test_the_two_agent_variant_is_repeatable_and_keeps_the_old_fixture(self):
        with tempfile.TemporaryDirectory() as root:
            outputs = []
            for run in ('first', 'second'):
                folder = Path(root) / run
                folder.mkdir()
                for name in ('annonces.csv', 'modeles.csv'):
                    shutil.copyfile(HERE / name, folder / name)
                made = subprocess.run([sys.executable, '-I', str(HERE / 'generer.py'), '--with-on-request'], cwd=folder, capture_output=True, text=True)
                self.assertEqual(made.returncode, 0, made.stderr)
                names = ('concession-stock-vo-sur-demande.xlsx', 'modeles.json', 'attendu-sur-demande.json')
                outputs.append({n: hashlib.sha256((folder / n).read_bytes()).hexdigest() for n in names})
                book = openpyxl.load_workbook(folder / names[0], read_only=True, data_only=True)
                rows = list(book['Stock VO'].values)
                unknown = [r for r in rows if r[0] == 'VO-SUR-DEMANDE']
                self.assertEqual(len(unknown), 1)
                self.assertEqual(unknown[0][8], 'sur demande')
                book.close()
                oracle = json.loads((folder / names[2]).read_text())
                old = json.loads((HERE / 'attendu.json').read_text())
                self.assertEqual(oracle['answers'], old['answers'])
                self.assertEqual(oracle['listings'], old['listings'] + 1)
                self.assertEqual(oracle['traps']['VO-SUR-DEMANDE'], 'piège du prix sur demande')
                self.assertEqual(oracle['unknown_prices'], ['VO-SUR-DEMANDE'])
                self.assertFalse((folder / 'concession-stock-vo-sale.xlsx').exists())
            self.assertEqual(outputs[0], outputs[1], 'same pieces and judge oracle, byte for byte')


if __name__ == '__main__':
    unittest.main()
