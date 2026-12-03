#!/usr/bin/env python3
"""Read accounting files and process metadata; never invoke Ledger or a provider.

No command lines, environments, shell histories, prompts, credentials or vaults.
Output is aggregate evidence, not an authority to initialize a campaign ledger.
"""
import argparse
from collections import Counter, defaultdict
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re

DAY = '2026-12-03'
BLOCKED = ('.vault', 'credential', 'secret')
PRUNE = {'.git', 'node_modules', 'deps', 'incremental', 'registry', 'third_party', 'models', 'weights'}


def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def safe(path):
    return not any(word in str(path).lower() for word in BLOCKED)


def stamp(path):
    stat = path.stat()
    return dict(device=stat.st_dev, inode=stat.st_ino, bytes=stat.st_size,
                mtime_ns=stat.st_mtime_ns)


def ledger(path):
    before = stamp(path)
    counts = Counter()
    calls = defaultdict(dict)
    all_calls = defaultdict(dict)
    first = last = None
    all_dates = Counter()
    with path.open() as stream:
        for raw in stream:
            counts['physical_lines'] += 1
            try:
                line = json.loads(raw)
                if not isinstance(line, dict) or not {'day', 'kind', 'id', 'tokens'} <= line.keys():
                    counts['other_schema'] += 1
                    continue
            except (ValueError, UnicodeError):
                counts['malformed'] += 1
                continue
            day = line.get('day')
            if isinstance(day, str) and re.fullmatch(r'\d{4}-\d{2}-\d{2}', day):
                all_dates[day] += 1
            else:
                counts['invalid_day'] += 1
            t = line.get('t', '')
            timestamp_day = None
            if isinstance(t, str) and re.fullmatch(r'\d{4}-\d{2}-\d{2}T[0-9:.+Z-]+', t):
                first = min(first, t) if first else t
                last = max(last, t) if last else t
                try:
                    moment = datetime.fromisoformat(t.replace('Z', '+00:00'))
                    if moment.tzinfo is not None:
                        timestamp_day = moment.astimezone(timezone.utc).date().isoformat()
                except ValueError:
                    pass
            if timestamp_day == DAY:
                counts['utc_timestamp_day_lines'] += 1
            if isinstance(line['id'], str) and line['kind'] in ('reserve', 'settle'):
                all_calls[line['id']][line['kind']] = {'free': line.get('free'), 'tokens': line.get('tokens')}
            # A settle keeps the reserve's day/month but has its own wall timestamp.
            if day != DAY and timestamp_day != DAY:
                continue
            counts['day_lines'] += 1
            kind = line.get('kind')
            if kind not in ('reserve', 'settle'):
                counts['invalid_kind'] += 1
                continue
            counts[kind] += 1
            if not isinstance(line['id'], str):
                counts['invalid_id'] += 1
                continue
            if kind in calls[line['id']]:
                counts['duplicate_kind'] += 1
            # Keep only billing fields in memory, never export raw records/identities.
            calls[line['id']][kind] = {k: line.get(k) for k in ('tokens', 'free', 'pid', 'started')}
    for pair in calls.values():
        if 'settle' in pair:
            counts['settled_ids'] += 1
            counts['settled_paid_flag' if not pair['settle'].get('free') else 'settled_free_flag'] += 1
            if pair['settle'].get('tokens') is None:
                counts['settled_without_usage'] += 1
            if 'reserve' not in pair:
                counts['settled_without_reserve'] += 1
        else:
            counts['open_ids_conservative'] += 1
            if not pair['reserve'].get('free'):
                counts['open_paid_flag'] += 1
            # Never release old reservations because a PID died or because of age.
    for pair in all_calls.values():
        if 'reserve' in pair and 'settle' not in pair:
            counts['all_month_open_ids_conservative'] += 1
            if not pair['reserve'].get('free'):
                counts['all_month_open_paid_flag'] += 1
    digest = sha(path)
    after = stamp(path)
    return dict(path=str(path), before=before, after=after, stable=before == after,
                sha256=digest, counts=dict(counts), date_counts=dict(all_dates),
                first_t=first, last_t=last)


def price(path):
    before = stamp(path)
    data = json.loads(path.read_text())
    names = list(data.get('prices', {}))
    return dict(path=str(path), before=before, stable=before == stamp(path), sha256=sha(path),
                currency=data.get('currency'), monthly_cap=data.get('monthly_cap'),
                daily_cap=data.get('daily_cap'), free_private_hosts=data.get('free_private_hosts'),
                tariffs_count=len(names), has_deepseek=any('deepseek' in x.lower() for x in names))


def processes():
    rows = []
    boot = next(int(x.split()[1]) for x in Path('/proc/stat').read_text().splitlines() if x.startswith('btime '))
    ticks = os.sysconf('SC_CLK_TCK')
    for p in Path('/proc').iterdir():
        if not p.name.isdigit():
            continue
        try:
            if p.stat().st_uid != os.getuid():
                continue
            exe = os.readlink(p / 'exe')
            if not any(x in Path(exe).name for x in ('rag3weaver', 'rag3daemon', 'nect4r')):
                continue
            fields = (p / 'stat').read_text().rsplit(')', 1)[1].split()
            fds = []
            for fd in (p / 'fd').iterdir():
                try:
                    value = os.readlink(fd)
                    if safe(value) and any(x in value for x in ('usage/', 'demo-campaign', '.log', '.jsonl')):
                        fds.append(value)
                except OSError:
                    pass
            rows.append(dict(pid=int(p.name), ppid=int(fields[1]), state=fields[0],
                started_ticks=int(fields[19]), started_utc=datetime.fromtimestamp(boot + int(fields[19]) / ticks,
                    timezone.utc).isoformat(), exe=exe, cwd=os.readlink(p / 'cwd'), log_fds=sorted(set(fds))))
        except (OSError, ValueError, IndexError):
            pass
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    home = Path.home()
    roots = [home / '.local/state/rag3weaver', home / '.local/share/rag3weaver', Path('/tmp'), Path('/dev/shm')]
    for parent, words in [(home / '.cache', ('rag3weaver', 'banc', 'demo', 'essai', 'campaign', 'campagne')),
                           (home, ('essai', 'banc', 'demo', 'campaign', 'campagne'))]:
        roots += [p for p in parent.iterdir() if p.is_dir() and not p.is_symlink() and safe(p)
                  and any(p.name.lower().startswith(word) for word in words)]
    errors = []
    paths = set()
    directories = 0
    for root in roots:
        if not root.is_dir() or root.is_symlink() or not safe(root):
            continue
        for base, dirs, files in os.walk(root, followlinks=False, onerror=lambda e: errors.append(str(e.filename))):
            dirs[:] = [d for d in dirs if d not in PRUNE and safe(Path(base) / d)
                and not d.startswith(('target', 'build-')) and not d.endswith(('.fts', '.checkpoints', '.extensions'))]
            directories += 1
            for name in files:
                if re.fullmatch(r'20[0-9]{2}-(0[1-9]|1[0-2])\.jsonl', name):
                    path = Path(base) / name
                    if safe(path) and not path.is_symlink():
                        paths.add(path)
    ledgers = []
    prices = set()
    for path in sorted(paths):
        try:
            ledgers.append(ledger(path))
        except (OSError, UnicodeError) as error:
            errors.append(str(path) + ':' + type(error).__name__)
        prices.add(path.parent.parent / 'prices.json')
        text = str(path)
        suffix = '/.local/state/rag3weaver/usage/' + path.name
        if text.endswith(suffix):
            prices.add(Path(text[:-len(suffix)]) / '.config/rag3weaver/prices.json')
    prices.add(home / '.config/rag3weaver/prices.json')
    price_rows = []
    for path in sorted(prices):
        if safe(path) and path.is_file() and not path.is_symlink():
            try:
                price_rows.append(price(path))
            except (OSError, ValueError):
                errors.append(str(path) + ':unreadable-prices')
    prospective = home / '.local/state/rag3weaver/demo-campaign'
    data = dict(schema=1, host=os.uname().nodename, utc_day=DAY,
        observed_at=datetime.now(timezone.utc).isoformat(), roots=[str(x) for x in roots],
        directories=directories, exclusions=sorted(PRUNE) + list(BLOCKED) + ['target*', 'build-*', 'no symlinks'],
        errors=errors, ledgers=ledgers, price_candidates=price_rows, processes=processes(),
        prospective=dict(path=str(prospective), exists=prospective.is_dir(),
                         entry_names=sorted(x.name for x in prospective.iterdir()) if prospective.is_dir() else []),
        coverage='incomplete: filenames do not enumerate closed/unmetered launches or all custom ledger names')
    with args.output.open('x') as out:
        json.dump(data, out, indent=2, sort_keys=True)
        out.write('\n')
    print(json.dumps(dict(host=data['host'], output=str(args.output), sha256=sha(args.output),
        ledgers=len(ledgers), positive_day_ledgers=sum(x['counts'].get('day_lines', 0) > 0 for x in ledgers),
        errors=len(errors), processes=len(data['processes']))))


if __name__ == '__main__':
    main()
