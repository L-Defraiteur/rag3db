"""Exercise the agent's real MCP list and call routes in a disposable project."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from create import create


HERE = Path(__file__).resolve().parent
PROJECT = HERE.parents[1]
PAGES = [
    {"name": "Accueil.dc.html", "template": "<h1>{{titre}}</h1>",
     "renderVals": "return {titre: 'Vue générale'};", "x": -10, "y": 17, "w": 800, "h": 600},
    {"name": "Detail.dc.html", "jsx": "class Component extends DCLogic { render() { return <article>Détail</article>; } }",
     "x": 820, "y": 17, "w": 400, "h": 300},
]


def call(name, **args):
    return "tools/call", {"name": name, "arguments": args}


class AgentDesignTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(dir=PROJECT)
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.design = self.root / "tools/design"
        shutil.copytree(HERE, self.design, ignore=shutil.ignore_patterns("__pycache__", "data"))
        self.env = {"PATH": os.environ["PATH"], "HOME": tmp.name, "TMPDIR": tmp.name,
                    "PYTHONDONTWRITEBYTECODE": "1", "RAG3DB_BUFFER_POOL_SIZE": str(256 << 20)}

    def mcp(self, *requests):
        commands = "".join(json.dumps({"jsonrpc": "2.0", "id": i, "method": op, "params": args}) + "\n"
                           for i, (op, args) in enumerate(requests, 1))
        run = subprocess.run([os.environ.get("RAG3WEAVER_BACKEND", "rag3weaver-backend"), "mcp",
                              "--standalone", "--manifest", self.design / "agent/backend.json"],
                             cwd=self.root, env=self.env, input=commands, text=True, capture_output=True, timeout=60)
        self.assertEqual(run.returncode, 0, run.stderr)
        answers = [json.loads(line) for line in run.stdout.splitlines()]
        self.assertEqual([a["id"] for a in answers], list(range(1, len(requests) + 1)), run.stderr)
        for answer in answers:
            self.assertIn("result", answer, answer)
        return [a["result"] for a in answers]

    def test_agent_lists_creates_and_reads_two_boards(self):
        esbuild = "extension/rag3weaver/ui/ide/node_modules/.bin/esbuild"
        binary = PROJECT / esbuild
        target = self.root / esbuild
        target.parent.mkdir(parents=True)
        compiler = str(binary) if binary.is_file() else shutil.which("esbuild")
        self.assertIsNotNone(compiler, "Install the IDE dependencies or put esbuild on PATH")
        compiler = Path(compiler).resolve(strict=True)
        package = compiler.parent.parent
        if (package / "package.json").is_file() and json.loads(
                (package / "package.json").read_text())["name"] == "esbuild":
            # npm --ignore-scripts leaves a JS launcher, not a standalone ELF.
            # Keep its real package and platform binary inside the workspace:
            # the command sandbox cannot read the original installation.
            modules = target.parent.parent
            shutil.copytree(package, modules / "esbuild")
            platforms = package.parent / "@esbuild"
            if platforms.is_dir():
                shutil.copytree(platforms, modules / "@esbuild")
            target.symlink_to("../esbuild/bin/esbuild")
        else:
            shutil.copy2(compiler, target)
        spec = {"name": "demo", "title": "Le projet", "pages": PAGES}
        listing, saved, created, retry = self.mcp(
            ("tools/list", {}), call("save_design_draft", draft=spec), call("create_design"), call("create_design"))
        self.assertEqual({tool["name"] for tool in listing["tools"]}, {"save_design_draft", "create_design"})
        self.assertFalse(saved["isError"], saved)
        self.assertFalse(created["isError"], created)
        artifact = self.root / "demo"
        self.assertTrue((artifact / "canvas.json").is_file(), created)
        canvas = json.loads((artifact / "canvas.json").read_text())
        self.assertEqual(canvas["v"], 3)
        self.assertEqual(canvas["title"], "Le projet")
        self.assertEqual(canvas["order"], [p["name"] for p in PAGES])
        for page in PAGES:
            self.assertEqual(canvas["boards"][page["name"]], {k: page[k] for k in ("x", "y", "w", "h")})
            source = (artifact / page["name"]).read_text()
            self.assertIn("data-props='{}'", source)
            self.assertIn(page.get("template") or page["jsx"], source)
        self.assertTrue(retry["isError"], retry)
        self.assertIn("destination already exists", retry["content"][0]["text"])
        receipt = json.loads(created["content"][0]["text"])
        self.assertEqual(receipt, {"pages": 2, "canvas": "demo/canvas.json", "preview": "demo/design.html"})
        rebuilt = self.root / "preview.html"
        for args in [["validate", artifact], ["render", artifact, "-o", rebuilt]]:
            read = subprocess.run([sys.executable, self.design / "reader.py", *args], env=self.env,
                                  capture_output=True, text=True, timeout=30)
            self.assertEqual(read.returncode, 0, read.stderr)
        self.assertIn('sandbox="allow-scripts"', rebuilt.read_text())
        self.assertEqual(rebuilt.read_bytes(), (self.root / receipt["preview"]).read_bytes())

    def test_invalid_names_refused_by_runtime_before_saving_draft(self):
        names = ["../outside", "demo;pwd", "demo\n", "-option"]
        results = self.mcp(*(call("save_design_draft", draft={"name": name, "pages": PAGES}) for name in names))
        for result in results:
            self.assertTrue(result["isError"], result)
            self.assertIn("schema", result["content"][0]["text"].lower())
        self.assertFalse((self.root / "design.draft.json").exists())

    def test_bad_second_page_leaves_no_publication(self):
        spec = {"name": "demo", "pages": [PAGES[0], {**PAGES[0], "name": "Bad.dc.html", "renderVals": "return #;"}]}
        (self.root / "design.draft.json").write_text(json.dumps(spec))
        with self.assertRaisesRegex(ValueError, "Bad.dc.html"):
            create(self.root)
        self.assertFalse((self.root / "demo").exists())
        self.assertFalse(list(self.root.glob(".design-*")))

    def test_destination_created_during_render_is_preserved(self):
        spec = {"name": "demo", "pages": [PAGES[0]]}
        (self.root / "design.draft.json").write_text(json.dumps(spec))
        dest = self.root / "demo"

        def concurrent_creation(_design, output):
            output.write_text("finished")
            dest.mkdir()

        with patch("create.write_preview", concurrent_creation):
            with self.assertRaises(FileExistsError):
                create(self.root)
        self.assertEqual(list(dest.iterdir()), [])


if __name__ == "__main__":
    unittest.main()
