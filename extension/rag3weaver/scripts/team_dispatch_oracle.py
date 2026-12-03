"""Offline judge for the A17 fixture. Never writes product state or calls a model."""
import csv
import io
import re


def evaluate_report(report, source):
    rows = list(csv.DictReader(io.StringIO(source)))
    expected = {r['order'] for r in rows if r['status'] == 'ready' and r['day'] == 'Wednesday'}
    mentioned = set(re.findall(r'\b[A-Z][0-9]{2,}\b', report))
    return {'expected': sorted(expected), 'selected': sorted(mentioned),
            'pass': mentioned == expected and 'notes/deliveries.csv' in report}
