#!/usr/bin/env python3
"""Validate UTC timestamps and unresolved pairs only in the known real ledger families."""
import argparse
from collections import Counter, defaultdict
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path


def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('inventory', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    inventory = json.loads(args.inventory.read_text())
    home = Path.home()
    families = [home / '.local/state/rag3weaver/usage',
                home / 'essai-petites-mains/home/.local/state/rag3weaver/usage',
                home / '.cache/rag3weaver-build/ed-hote-jetable/home/.local/state/rag3weaver/usage']
    result = []
    for record in inventory['ledgers']:
        path = Path(record['path'])
        if path.parent not in families:
            continue
        if path.is_symlink() or sha(path) != record['sha256']:
            raise ValueError('real ledger changed since snapshot: ' + str(path))
        counts = Counter()
        pairs = defaultdict(dict)
        first = last = None
        with path.open() as stream:
            for raw in stream:
                line = json.loads(raw)
                moment = datetime.fromisoformat(line['t'].replace('Z', '+00:00'))
                if moment.tzinfo is None:
                    raise ValueError('timestamp without timezone')
                at = moment.astimezone(timezone.utc).isoformat()
                first = min(first, at) if first else at
                last = max(last, at) if last else at
                counts['rows'] += 1
                if at[:10] == inventory['utc_day']:
                    counts['utc_day_rows'] += 1
                if line['day'] == inventory['utc_day']:
                    counts['reserve_day_rows'] += 1
                if line['kind'] not in ('reserve', 'settle'):
                    raise ValueError('unknown ledger kind')
                pair = pairs[line['id']]
                if line['kind'] in pair:
                    counts['duplicate_kind'] += 1
                pair[line['kind']] = {k: line.get(k) for k in ('t', 'day', 'free', 'tokens', 'pid', 'started')}
        unresolved = []
        for ident, pair in pairs.items():
            if 'reserve' in pair and 'settle' not in pair:
                line = pair['reserve']
                unresolved.append(dict(id_sha256=hashlib.sha256(ident.encode()).hexdigest(),
                    reservation_day=line['day'], t=line['t'], free=line['free'], tokens=line['tokens'],
                    has_pid=line['pid'] is not None, has_start=line['started'] is not None))
            if 'settle' in pair and 'reserve' not in pair:
                counts['settle_without_reserve'] += 1
        if sha(path) != record['sha256']:
            raise ValueError('real ledger changed during analysis')
        result.append(dict(path=str(path), sha256=record['sha256'], counts=dict(counts),
                           first_utc=first, last_utc=last, unresolved=unresolved))
    output = dict(schema_version=1, host=inventory['host'], utc_day=inventory['utc_day'],
                  source_inventory_sha256=sha(args.inventory), real_ledger_analysis=result,
                  observed_at=datetime.now(timezone.utc).isoformat())
    with args.output.open('x') as stream:
        json.dump(output, stream, sort_keys=True, indent=2)
        stream.write('\n')
    print(json.dumps(dict(output=str(args.output), sha256=sha(args.output), real_files=len(result),
        rows=sum(x['counts']['rows'] for x in result),
        utc_day_rows=sum(x['counts'].get('utc_day_rows', 0) for x in result),
        unresolved=sum(len(x['unresolved']) for x in result))))


if __name__ == '__main__':
    main()
