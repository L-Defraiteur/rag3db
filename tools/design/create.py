"""Publish an ordered design draft to a new canvas v3 directory in the workspace."""
import json
from pathlib import Path
import re
import sys
import subprocess
import tempfile

from reader import decode, read_design, require, write_preview


def page_source(name, page):
    if "jsx" in page:
        require("template" not in page and "renderVals" not in page, f"{name}: choose JSX or x-dc")
        jsx = page["jsx"]
        require(isinstance(jsx, str) and not re.search(r"</script\b", jsx, re.I),
                f"{name}: expected JSX component source without a closing script tag")
        return f"""<script type="text/jsx" data-dc-script data-props='{{}}'>
{jsx}
</script>
"""
    template = page.get("template")
    logic = page.get("renderVals", "return {};")
    require(isinstance(template, str) and template.strip(), f"{name}: expected template HTML")
    require(isinstance(logic, str) and not re.search(r"</script\b", logic, re.I),
            f"{name}: expected a renderVals method body without a closing script tag")
    return (f"<x-dc>\n{template}\n</x-dc>\n"
            "<script type=\"text/x-dc\" data-dc-script data-props='{}'>\n"
            f"class Component extends DCLogic {{\n  renderVals() {{\n{logic}\n  }}\n}}\n"
            "</script>\n")


def write_draft(draft, stage):
    require(isinstance(draft, dict), "expected an object with pages")
    pages = draft.get("pages")
    require(isinstance(pages, list) and pages, "pages must be a non-empty array")
    canvas = {"v": 3, "boards": {}, "order": []}
    if "title" in draft:
        require(isinstance(draft["title"], str), "title must be text")
        canvas["title"] = draft["title"]
    for index, page in enumerate(pages, 1):
        require(isinstance(page, dict), f"page {index} must be an object")
        name = page.get("name")
        require(isinstance(name, str) and name.endswith(".dc.html") and Path(name).name == name
                and "\\" not in name, f"page {index} needs a local .dc.html filename")
        require(name not in canvas["boards"], f"duplicate page {name}")
        board = {key: page[key] for key in ("x", "y", "w", "h", "title") if key in page}
        if "title" in board:
            require(isinstance(board["title"], str), f"{name}: title must be text")
        canvas["boards"][name] = board
        canvas["order"].append(name)
        (stage / name).write_text(page_source(name, page), encoding="utf-8")
    (stage / "canvas.json").write_text(json.dumps(canvas, ensure_ascii=False, indent=2) + "\n",
                                       encoding="utf-8")


def create(root):
    spec = root / "design.draft.json"
    require(spec.is_file() and not spec.is_symlink(), f"{spec.name}: expected a local draft file")
    draft = decode(spec.read_text(encoding="utf-8"))
    require(isinstance(draft, dict), "expected a design draft object")
    name = draft.get("name")
    require(isinstance(name, str) and re.fullmatch(r"[a-z0-9][a-z0-9_-]{0,63}", name), "invalid design name")
    dest = root / name
    require(not dest.exists() and not dest.is_symlink(), f"{name}: destination already exists")
    with tempfile.TemporaryDirectory(prefix=".design-", dir=root) as tmp:
        stage = Path(tmp) / "design"
        stage.mkdir()
        write_draft(draft, stage)
        validated = read_design(stage)
        write_preview(validated, stage / "design.html")
        # POSIX rename can replace an existing empty directory. Reserve the name
        # exclusively after rendering, then replace our empty reservation.
        dest.mkdir()
        try:
            stage.rename(dest)
        except OSError:
            dest.rmdir()
            raise
    return {"canvas": f"{name}/canvas.json", "preview": f"{name}/design.html", "pages": len(validated["pages"])}


def main():
    try:
        print(json.dumps(create(Path.cwd()), ensure_ascii=False))
        return 0
    except (OSError, ValueError, subprocess.SubprocessError) as err:
        print(err, file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
