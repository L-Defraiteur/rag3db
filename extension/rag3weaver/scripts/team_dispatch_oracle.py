"""Offline A17 judge. Reads evidence; never writes product state or calls a model."""
import csv
import io
import json
import re
import sys


def evaluate_report(report, source):
    rows = list(csv.DictReader(io.StringIO(source)))
    expected = {r['order'] for r in rows if r['status'] == 'ready' and r['day'] == 'Wednesday'}
    blocks = []
    current = None
    for line in report.splitlines():
        heading = re.match(r'^#{1,6}\s+(.+?)\s*$', line)
        if heading:
            if current is not None:
                blocks.append('\n'.join(current))
            current = [] if heading[1].casefold() in {'résultat', 'result', 'results', 'conclusion'} else None
        elif current is not None:
            current.append(line)
    if current is not None:
        blocks.append('\n'.join(current))
    # A concise answer need not have headings. Ambiguous prose stays unqualified.
    candidates = blocks if blocks else [report]
    selected = [set(re.findall(r'\b[A-Z][0-9]{2,}\b', text)) for text in candidates]
    return {'expected': sorted(expected), 'selected_in_answer_blocks': [sorted(ids) for ids in selected],
            'answer_blocks': candidates, 'source_cited': 'notes/deliveries.csv' in report,
            'pass': bool(selected) and all(ids == expected for ids in selected) and 'notes/deliveries.csv' in report}


def tool_payload(text):
    decoder = json.JSONDecoder()
    for match in re.finditer(r'\{', text):
        try:
            value, end = decoder.raw_decode(text[match.start():])
        except ValueError:
            continue
        if isinstance(value, dict) and isinstance(value.get('result'), dict):
            return value, text[:match.start()]
    raise ValueError('no structured delegated result after native warning prefix')


def review(trace, source):
    report = evaluate_report(trace['output'], source)
    child, warning = tool_payload(trace['ui']['child_return'])
    result = child['result']
    read = any(e.get('tool') == 'read_file' and e.get('outcome') == 'ok'
               and 'notes/deliveries.csv' in e.get('target', '') for e in result.get('trace', []))
    events = [e for j in trace['journals'] for e in j.get('evenements', []) if e.get('kind') == 'ToolCallFinished']
    done = [json.loads(e['result_excerpt']) for e in events if e.get('tool') == 'step_done' and e.get('ok')]
    # Observed declaration, distinct from our checks. Never assigned back to the product.
    declared = any(e.get('succeeded') is True for e in done)
    checked = {'report': report['pass'], 'visible_A17': 'A17' in trace['ui']['text'],
               'child_finished': result.get('status', {}).get('state') == 'finished', 'child_read_source': read,
               'child_billed_with_ancestry': any(l['kind'] == 'settle' and l['caller']['agent'] == 'analyste'
                                               and l.get('ancestor_runs') for l in trace['billing']['lines'])}
    return {'product_observed': {'step_done_succeeded': declared, 'tools': [e['tool'] for e in events]},
            'judge_checks': checked, 'report_analysis': report, 'native_warning_prefix': warning,
            'child_trace': result.get('trace'), 'child_report': result.get('report'),
            'judge_pass': all(checked.values()), 'mode': 'offline, no product mutation, no model call'}


if __name__ == '__main__':
    from pathlib import Path
    outcome = review(json.loads(Path(sys.argv[1]).read_text()), Path(sys.argv[2]).read_text())
    print(json.dumps(outcome, ensure_ascii=False, indent=2))
    sys.exit(0 if outcome['judge_pass'] and outcome['product_observed']['step_done_succeeded'] else 1)
