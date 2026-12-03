import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


READER = Path(__file__).with_name("reader.py")
PAGE = """<x-dc><sc-for list="{{rows}}" as="row"><button onclick="{{row.pick}}">{{row.name}}</button></sc-for></x-dc>
<script type="text/x-dc" data-dc-script data-props='{}'>
class Component extends DCLogic { renderVals() { return {rows: []}; } }
</script>"""


class DesignReaderTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.page = self.root / "Board.dc.html"
        self.page.write_text(PAGE)
        self.canvas = {"v": 3, "order": [self.page.name], "boards": {
            self.page.name: {"x": -10, "y": 17, "w": 800, "h": 600}
        }}

    def run_reader(self, *args):
        (self.root / "canvas.json").write_text(json.dumps(self.canvas))
        return subprocess.run([sys.executable, READER, *args], text=True, capture_output=True)

    def test_validate_and_read_board(self):
        result = self.run_reader("validate", self.root)
        self.assertEqual(result.returncode, 0, result.stderr)
        output = self.root / "preview.html"
        result = self.run_reader("render", self.root, "-o", output)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('sandbox="allow-scripts"', output.read_text())

    def test_jsx_board_for_authors(self):
        self.page.write_text("""<script type="text/jsx" data-dc-script>
class Component extends DCLogic { render() { return <button>Hello JSX</button>; } }
</script>""")
        result = self.run_reader("render", self.root, "-o", self.root / "shared.html")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Hello JSX", (self.root / "shared.html").read_text())

    def test_order_must_cover_boards_once(self):
        self.canvas["order"] *= 2
        result = self.run_reader("validate", self.root)
        self.assertEqual(result.returncode, 1)
        self.assertIn("order", result.stderr)

    def test_missing_loop_input(self):
        self.page.write_text(PAGE.replace('list="{{rows}}"', ''))
        result = self.run_reader("validate", self.root)
        self.assertEqual(result.returncode, 1)
        self.assertIn("sc-for", result.stderr)

    def test_invalid_component_syntax(self):
        self.page.write_text(PAGE.replace("rows: []", "rows: #"))
        result = self.run_reader("validate", self.root)
        self.assertEqual(result.returncode, 1)
        self.assertIn(self.page.name, result.stderr)


if __name__ == "__main__":
    unittest.main()
