"""Align a real agent's trace on the ideal path declared beside its test, and write the report to fill in.

    python3 -I scripts/agent_path_align.py tests/agent-paths/<test>.json <trace.json> [--out report.md]

The ideal path (`tests/agent-paths/<test>.json`) lists the steps the ideal agent takes: its tool, its essential
arguments, why it is the best choice, what it brings. The trace is what a real agent did: a JSON list of calls
`{"tool", "arguments", "ok", "error_kind", "bytes", "ms"}` — or a run journal (`journal_des_runs`), or a list of them,
whose `evenements` give the calls (`ToolCallStarted` then `ToolCallFinished`) and the model calls (`LlmCall`).

Each call is keyed by its tool and, for a graph, by the node types it plays, a declaration or an ingestion with its
name (`run_graph[DeclareEntityNode:Produit]`); the two
sequences are aligned on these keys (the longest common subsequence). The report says, step by step: matched, extra
(the agent did more), missing (the ideal step was not done), another tool in its place; the calls that failed and
those repeated with the same arguments; then the counts by tool, side by side. The last column is the verdict, left to
fill: (a) our descriptions or results are at fault → a fix on our side; (b) the model is at fault — the information was
there; (c) the ideal path was wrong — the agent found better, the path is corrected.
"""
import argparse
import difflib
import json
import re
import sys
from collections import Counter

NODE = re.compile(r'\[\s*"?\s*([A-Z][A-Za-z]+Node)(?:\(([^)]*)\))?')
NAMED = re.compile(r"\b(?:name|entity)\s*=\s*'([^']+)'")


def key(tool, arguments):
    """A call's key: its tool, and for a graph the node types it plays, the declared ones first."""
    if isinstance(arguments, str):
        try:
            arguments = json.loads(arguments)
        except ValueError:
            arguments = {}
    arguments = arguments or {}
    if tool in ("run_graph", "validate_graph"):
        nodes = []
        for node, config in NODE.findall(arguments.get("mermaid", "") or ""):
            named = NAMED.search(config or "")
            nodes.append(f"{node}:{named.group(1)}" if named and node.startswith(("Declare", "Ingest")) else node)
        main = [n for n in nodes if n != "ValueNode"] or nodes
        return f"{tool}[{','.join(sorted(set(main)))}]"
    return tool


def calls_of_journal(j):
    """The calls of one run journal, in order, with what they returned."""
    out, open_ = [], {}
    for e in j.get("evenements", []):
        k = e.get("kind")
        if k == "ToolCallStarted":
            c = {"tool": e.get("tool"), "arguments": e.get("arguments"), "ok": None, "error_kind": None, "bytes": None, "ms": None}
            open_[e.get("call_id")] = c
            out.append(c)
        elif k == "ToolCallFinished" and e.get("call_id") in open_:
            c = open_[e["call_id"]]
            c.update(ok=e.get("ok"), error_kind=e.get("error_kind"), bytes=e.get("bytes"), ms=e.get("ms"))
    return out


def models_of_journal(j):
    return [e for e in j.get("evenements", []) if e.get("kind") == "LlmCall"]


def load_trace(path):
    data = json.load(open(path, encoding="utf-8"))
    journals = data if isinstance(data, list) and data and isinstance(data[0], dict) and "evenements" in data[0] else None
    if isinstance(data, dict) and "evenements" in data:
        journals = [data]
    if journals is not None:
        calls, models = [], []
        # The journals in the order they began: a list read from disk has no order, and a journal carries no hour; its
        # run's id does, `<kind>-<hex time>-<counter>`.
        def began(j):
            parts = str(j.get("run") or "").split("-")
            try:
                return (int(parts[-2], 16), int(parts[-1]))
            except (IndexError, ValueError):
                return (0, 0)
        journals = sorted(journals, key=began)
        for j in journals:
            calls += calls_of_journal(j)
            models += models_of_journal(j)
        return calls, models
    if isinstance(data, dict) and "calls" in data:
        return data["calls"], data.get("models", [])
    return data, []


def short(v, n=90):
    s = v if isinstance(v, str) else json.dumps(v, ensure_ascii=False)
    s = " ".join(s.split())
    return s if len(s) <= n else s[: n - 1] + "…"


def report(ideal, calls, models):
    steps = ideal["steps"]
    want = [key(s["tool"], s.get("args")) for s in steps]
    got = [key(c["tool"], c.get("arguments")) for c in calls]
    rows = []
    sm = difflib.SequenceMatcher(a=want, b=got, autojunk=False)
    for op, i1, i2, j1, j2 in sm.get_opcodes():
        if op == "equal":
            for d in range(i2 - i1):
                rows.append(("=", i1 + d, j1 + d))
        elif op == "delete":
            rows += [("missing", i, None) for i in range(i1, i2)]
        elif op == "insert":
            rows += [("extra", None, j) for j in range(j1, j2)]
        else:  # replace: pair what can be paired, the rest extra or missing
            n = min(i2 - i1, j2 - j1)
            rows += [("other tool", i1 + d, j1 + d) for d in range(n)]
            rows += [("missing", i, None) for i in range(i1 + n, i2)]
            rows += [("extra", None, j) for j in range(j1 + n, j2)]
    seen, repeats = Counter(), set()
    for j, c in enumerate(calls):
        sig = (c["tool"], short(c.get("arguments"), 10**6))
        seen[sig] += 1
        if seen[sig] > 1:
            repeats.add(j)
    lines = [f"# Alignment of a real pass on the ideal path", "",
             f"Test: `{ideal.get('test', '?')}`", "",
             f"Ideal: {len(steps)} steps. Real: {len(calls)} tool calls, {len(models)} model calls"
             f"{'' if not models else ''}.", "",
             "| # | ideal step | real call | status | failed / repeated | verdict (a/b/c) |",
             "|---|---|---|---|---|---|"]
    for n, (status, i, j) in enumerate(rows, 1):
        st = f"{i + 1}. {want[i]}" if i is not None else ""
        rc = calls[j] if j is not None else None
        rcs = f"{j + 1}. {got[j]} {short(rc.get('arguments'), 60)}" if rc else ""
        flags = []
        if rc and rc.get("ok") is False:
            flags.append(f"failed ({rc.get('error_kind') or '?'})")
        if j in repeats:
            flags.append("same call again")
        lines.append(f"| {n} | {st} | {rcs.replace('|', '¦')} | {status} | {', '.join(flags)} | |")
    lines += ["", "## By tool", "", "| tool | ideal | real |", "|---|---|---|"]
    ci, cr = Counter(want), Counter(got)
    for t in sorted(set(ci) | set(cr)):
        lines.append(f"| {t} | {ci.get(t, 0)} | {cr.get(t, 0)} |")
    failed = sum(1 for c in calls if c.get("ok") is False)
    extra = sum(1 for r in rows if r[0] == "extra")
    missing = sum(1 for r in rows if r[0] == "missing")
    lines += ["", f"Extra calls: {extra}. Missing steps: {missing}. Failed calls: {failed}. Repeated calls: {len(repeats)}."]
    if models:
        # Event::LlmCall journals use prompt/completion; older imported traces use input/output.
        tin = sum(m.get("prompt_tokens", (m.get("usage") or {}).get("input_tokens", 0) or m.get("input_tokens", 0) or 0) or 0 for m in models)
        tout = sum(m.get("completion_tokens", (m.get("usage") or {}).get("output_tokens", 0) or m.get("output_tokens", 0) or 0) or 0 for m in models)
        lines.append(f"Model calls: {len(models)}; tokens in {tin}, out {tout}.")
    lines += ["", "Verdicts: (a) our descriptions or results are at fault → fix on our side; (b) the model is at fault, the "
              "information was there → noted; (c) the ideal path was wrong, the agent found better → correct the path.", ""]
    return "\n".join(lines), {"extra": extra, "missing": missing, "failed": failed, "repeated": len(repeats), "real_calls": len(calls), "ideal_steps": len(steps)}


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("ideal")
    ap.add_argument("trace")
    ap.add_argument("--out")
    a = ap.parse_args()
    ideal = json.load(open(a.ideal, encoding="utf-8"))
    calls, models = load_trace(a.trace)
    text, summary = report(ideal, calls, models)
    if a.out:
        open(a.out, "w", encoding="utf-8").write(text)
    else:
        sys.stdout.write(text)
    sys.stderr.write(json.dumps(summary) + "\n")


if __name__ == "__main__":
    main()
