#!/usr/bin/env python3
"""The shipped catalogue exposes search_in_files, including the contextual relay."""
import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]

class SearchManifestTests(unittest.TestCase):
    def test_code_workspace_exposes_search(self):
        self.check('code/backend.json', 'ChunkTextNode')

    def test_code_snapshot_exposes_search(self):
        self.check('code/snapshot.json', 'ChunkTextNode')

    def test_atelier_exposes_contextual_search(self):
        self.check('atelier/backend.json', 'InvokeToolNode')

    def check(self, name, node):
        path = ROOT / 'templates/backends' / name
        manifest = json.loads(path.read_text())
        entry = manifest['tools'].get('search_in_files')
        self.assertIsInstance(entry, dict, f'{name}: search_in_files absent from the shipped catalogue')
        graph = (path.parent / entry['graph']).read_text()
        self.assertIn(node, graph)
        self.assertIn('%% tool: search_in_files', graph)
        if node == 'ChunkTextNode':
            self.assertTrue(entry['policy']['read_files'])
        else:
            self.assertIn('context json!', graph)
            self.assertIn("operation='search_in_files'", graph)

if __name__ == '__main__':
    unittest.main()
