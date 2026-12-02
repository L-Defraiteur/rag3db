"""Validate a DC canvas and turn its boards into one portable Hive design."""
import argparse
import base64
from html.parser import HTMLParser
import json
import math
from pathlib import Path
import re
import shutil
import subprocess
import sys


HERE = Path(__file__).parent
VOID = set("area base br col embed hr img input link meta param source track wbr".split())
IDENT = r"[A-Za-z_$][\w$]*"
PATH = IDENT + r"(?:\." + IDENT + ")*"
BIND = re.compile(r"{{\s*(" + PATH + r")\s*}}")
# The HTML parser folds attribute names. Restore SVG's case-sensitive spelling.
SVG_ATTRS = {name.lower(): name for name in
             "viewBox preserveAspectRatio gradientUnits gradientTransform markerWidth markerHeight refX refY".split()}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def object_pairs(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, f"duplicate key: {key}")
        result[key] = value
    return result


def decode(value):
    def invalid_number(raw):
        raise ValueError(f"non-finite JSON number: {raw}")
    return json.loads(value, object_pairs_hook=object_pairs, parse_constant=invalid_number)


class BoardParser(HTMLParser):
    def __init__(self):
        super().__init__()
        self.root = []
        self.stack = []
        self.templates = 0
        self.props = None
        self.in_logic = False
        self.jsx = False
        self.logic = ""

    def check_bindings(self, text):
        rest = BIND.sub("", text)
        require("{{" not in rest and "}}" not in rest, "unsupported or incomplete binding")

    def handle_starttag(self, tag, pairs):
        attrs = object_pairs(pairs)
        if tag == "x-dc":
            require(self.templates == 0, "duplicate x-dc")
            self.templates += 1
            self.stack.append((tag, self.root))
        elif tag == "script" and attrs.get("type") in ("text/x-dc", "text/jsx"):
            self.jsx = attrs["type"] == "text/jsx"
            require(not self.stack and self.props is None, "unexpected component script")
            require("data-dc-script" in attrs, "missing data-dc-script")
            self.props = decode(attrs.get("data-props", "{}"))
            require(isinstance(self.props, dict), "data-props must be an object")
            self.in_logic = True
        elif self.stack:
            require(tag not in {"script", "iframe", "object", "embed", "base", "meta"},
                    f"unsupported template tag <{tag}>")
            require(not tag.startswith("sc-") or tag in {"sc-for", "sc-if"}, f"unknown directive {tag}")
            if tag == "sc-for":
                require(BIND.fullmatch(attrs.get("list") or "") and
                        re.fullmatch(IDENT, attrs.get("as") or ""), "invalid sc-for list/as")
            if tag == "sc-if":
                require(BIND.fullmatch(attrs.get("value") or ""), "invalid sc-if value")
            for key, value in attrs.items():
                self.check_bindings(value or "")
                if key.startswith("on"):
                    require(BIND.fullmatch(value or "") or (key, value) == ("onsubmit", "return false"),
                            f"invalid {key} handler")
            children = []
            self.stack[-1][1].append([tag, {SVG_ATTRS.get(k, k): v or "" for k, v in attrs.items()}, children])
            if tag not in VOID:
                self.stack.append((tag, children))

    def handle_startendtag(self, tag, attrs):
        self.handle_starttag(tag, attrs)
        if tag not in VOID:
            self.handle_endtag(tag)

    def handle_endtag(self, tag):
        if self.in_logic and tag == "script":
            self.in_logic = False
        elif self.stack and tag not in VOID:
            require(self.stack[-1][0] == tag, f"unexpected </{tag}>, expected </{self.stack[-1][0]}>")
            self.stack.pop()

    def handle_data(self, data):
        if self.in_logic:
            self.logic += data
        elif self.stack:
            if self.stack[-1][0] != "style":
                self.check_bindings(data)
            self.stack[-1][1].append(data)

    def parse(self, source):
        self.feed(source)
        self.close()
        if self.jsx:
            require(not self.stack and not any(str(n).strip() for n in self.root), "JSX renders its own template")
        else:
            require(self.templates == 1 and not self.stack, "missing or unclosed x-dc")
        require(not self.in_logic and self.props is not None, "missing or unclosed component script")
        require(re.search(r"\bclass\s+Component\s+extends\s+DCLogic\b", self.logic)
                and re.search(r"\b" + ("render" if self.jsx else "renderVals") + r"\s*\(", self.logic),
                "missing Component or render method")
        if self.jsx:
            local = HERE.resolve().parents[1] / "extension/rag3weaver/ui/ide/node_modules/.bin/esbuild"
            esbuild = str(local) if local.is_file() else shutil.which("esbuild")
            require(esbuild, "JSX needs esbuild (install the Hive IDE dependencies or add esbuild to PATH)")
            compiled = subprocess.run([esbuild, "--loader=jsx", "--jsx-factory=preact.h",
                                       "--jsx-fragment=preact.Fragment", "--target=es2022"],
                                      input=self.logic, text=True, capture_output=True, timeout=15)
            require(compiled.returncode == 0, compiled.stderr.strip())
            self.logic = compiled.stdout
        # Parse only. The component is executed exclusively by the sandboxed preview.
        check = subprocess.run(["node", "--input-type=commonjs", "--check", "-"], input=self.logic, text=True,
                               capture_output=True, timeout=15)
        require(check.returncode == 0, check.stderr.strip())
        return {"tree": self.root, "props": self.props, "logic": self.logic, "jsx": self.jsx}


def bundle_assets(source, root, name):
    """Inline only recognized local image/font files named by the export."""
    cache = {}
    missing = set()

    def replace(match):
        reference = match[0]
        if reference in cache:
            return cache[reference]
        path = root / reference[1:]
        if not path.is_symlink() and path.is_file() and path.resolve().is_relative_to(root):
            data = path.read_bytes()
            types = {b"wOF2": "font/woff2", b"wOFF": "font/woff", b"\x89PNG\r\n\x1a\n": "image/png",
                     b"\xff\xd8\xff": "image/jpeg", b"GIF8": "image/gif"}
            mime = next((mime for prefix, mime in types.items() if data.startswith(prefix)), None)
            if data.startswith(b"RIFF") and data[8:12] == b"WEBP":
                mime = "image/webp"
            if mime:
                cache[reference] = f"data:{mime};base64," + base64.b64encode(data).decode("ascii")
                return cache[reference]
        missing.add(reference)
        cache[reference] = reference
        return reference

    result = re.sub(r"/_blob/[a-fA-F0-9]+(?![\w./-])", replace, source)
    if missing:
        print(f"{name}: {len(missing)} missing or unsupported /_blob/ asset(s)", file=sys.stderr)
    return result


def read_design(root):
    root = root.resolve(strict=True)
    metadata = root / "canvas.json"
    require(metadata.is_file() and not metadata.is_symlink(), "canvas.json must be a regular file")
    canvas = decode(metadata.read_text(encoding="utf-8"))
    require(isinstance(canvas, dict) and canvas.get("v") == 3, "expected canvas.json v3")
    boards = canvas.get("boards")
    order = canvas.get("order")
    require(isinstance(boards, dict) and boards, "empty or invalid boards")
    require(isinstance(order, list) and all(isinstance(n, str) for n in order)
            and len(order) == len(boards) and set(order) == set(boards), "order must name every board once")
    pages = {}
    for name in order:
        try:
            require(name.endswith(".dc.html") and Path(name).name == name and "\\" not in name,
                    "expected a local .dc.html filename")
            path = root / name
            require(path.is_file() and not path.is_symlink(), "missing or linked board file")
            board = boards[name]
            require(isinstance(board, dict), "invalid board")
            for key in ("x", "y", "w", "h"):
                n = board.get(key)
                require(type(n) in (float, int) and abs(n) <= sys.float_info.max and math.isfinite(n)
                        and (key in ("x", "y") or n > 0), f"invalid {key}")
            parser = BoardParser()
            pages[name] = parser.parse(bundle_assets(path.read_text(encoding="utf-8"), root, name))
        except (ValueError, OSError, subprocess.SubprocessError) as err:
            raise ValueError(f"{name}: {err}") from err
    return {"canvas": canvas, "pages": pages}


def write_preview(design, output):
    data = json.dumps(design, ensure_ascii=True).replace("<", "\\u003c")
    viewer = (HERE / "viewer.html").read_text(encoding="utf-8")
    library = (HERE / "vendor/preact.umd.js").read_text(encoding="utf-8")
    license_text = (HERE / "vendor/LICENSE.preact").read_text(encoding="utf-8")
    viewer = viewer.replace("/*PREACT*/", "/* Preact 10.29.2\n" + license_text + "*/\n" + library)
    output.write_text(viewer.replace("<!--DESIGN-->", '<script type="application/json" id="design">'
                                     + data + '</script>'), encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    for name in ("validate", "render"):
        command = commands.add_parser(name)
        command.add_argument("directory", type=Path)
        if name == "render":
            command.add_argument("-o", "--output", required=True, type=Path)
    args = parser.parse_args()
    try:
        design = read_design(args.directory)
        if args.action == "render":
            output = args.output.resolve()
            sources = [args.directory / name for name in ["canvas.json", *design["pages"]]]
            require(all(output != path.resolve() for path in sources), "output would overwrite an input")
            write_preview(design, output)
        print(f'{len(design["pages"])} board(s) validated')
        return 0
    except (ValueError, OSError, subprocess.SubprocessError) as err:
        print(err, file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
