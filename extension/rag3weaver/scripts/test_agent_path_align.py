"""CLI witnesses for the agent trace's token accounting, without a model."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).with_name("agent_path_align.py")


class TokenAccounting(unittest.TestCase):
    def run_report(self, trace):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "ideal.json").write_text(json.dumps({"test": "token-contract", "steps": []}))
            (root / "trace.json").write_text(json.dumps(trace))
            result = subprocess.run(
                [sys.executable, "-I", str(SCRIPT), str(root / "ideal.json"), str(root / "trace.json")],
                text=True, capture_output=True, timeout=5,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            return result.stdout

    def test_real_journal_counts_prompt_and_completion_tokens(self):
        report = self.run_report({"evenements": [
            {"kind": "LlmCall", "prompt_tokens": 71, "completion_tokens": 13},
            {"kind": "LlmCall", "prompt_tokens": 29, "completion_tokens": 7},
        ]})
        self.assertIn("Model calls: 2; tokens in 100, out 20.", report)

    def test_legacy_trace_keeps_its_usage_and_root_token_fields(self):
        report = self.run_report({"calls": [], "models": [
            {"usage": {"input_tokens": 71, "output_tokens": 13}},
            {"input_tokens": 29, "output_tokens": 7},
        ]})
        self.assertIn("Model calls: 2; tokens in 100, out 20.", report)


if __name__ == "__main__":
    unittest.main()
