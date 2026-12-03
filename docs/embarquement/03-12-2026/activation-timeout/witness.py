#!/usr/bin/env python3
"""Témoin ciblé de l'arrêt de la fixture ; aucun service installé contacté."""
import argparse
import json
from pathlib import Path
import runpy
import signal
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request


def child(fixture, journal, inject):
    if inject:
        bootstrap = threading.Thread._bootstrap_inner
        def delayed(self):
            time.sleep(.08)  # garantit que Thread.start attend son Event
            bootstrap(self)
        threading.Thread._bootstrap_inner = delayed
        armed = False
        def trace(frame, event, arg):
            nonlocal armed
            if event == 'call' and frame.f_code.co_name == 'process_request':
                armed = True
            if (armed and event == 'call' and
                    frame.f_code.co_name == '_acquire_restore' and
                    frame.f_code.co_filename.endswith('/threading.py')):
                armed = False
                print('WITNESS_SIGTERM_IN_ACQUIRE_RESTORE', file=sys.stderr, flush=True)
                signal.raise_signal(signal.SIGTERM)
            return trace
        sys.settrace(trace)
    sys.argv = [str(fixture), '--generation', 'timeout-witness', '--journal', str(journal)]
    runpy.run_path(str(fixture), run_name='__main__')


def case(fixture, inject):
    with tempfile.TemporaryDirectory(prefix='activation-stop-witness-') as td:
        root = Path(td)
        with (root/'stdout').open('w+') as out, (root/'stderr').open('w+') as err:
            proc = subprocess.Popen([sys.executable, __file__, str(fixture), '--child',
                                     str(root/'events'), *(['--inject'] if inject else [])],
                                    stdout=out, stderr=err)
            try:
                due = time.monotonic()+4
                address = None
                while time.monotonic() < due and proc.poll() is None:
                    out.seek(0)
                    for line in out.read().splitlines():
                        if line.startswith('adresse liée : '):
                            address = line.split(' : ', 1)[1]
                    if address:
                        break
                    time.sleep(.01)
                assert address, 'fixture non prête'
                if inject:
                    try:
                        urllib.request.urlopen('http://'+address+'/sante', timeout=1).read()
                    except Exception:
                        pass  # le résultat HTTP n'est pas le juge de ce témoin
                else:
                    proc.send_signal(signal.SIGTERM)
                try:
                    rc = proc.wait(timeout=.6)
                except subprocess.TimeoutExpired:
                    rc = None
                err.seek(0)
                stderr = err.read()
                events = (root/'events').read_text()
                result = dict(injected=inject, exited=rc is not None, rc=rc,
                              arrete='"event": "arrete"' in events,
                              marker='WITNESS_SIGTERM_IN_ACQUIRE_RESTORE' in stderr,
                              unlocked='RuntimeError: release unlocked lock' in stderr,
                              stderr=stderr, events=events)
                print(json.dumps(result, ensure_ascii=False), flush=True)
                if inject:
                    assert result['marker'] and result['unlocked'], 'injection non discriminante'
                    assert rc is None and not result['arrete'], 'arrêt non absorbé'
                else:
                    assert rc == 0 and result['arrete'], 'arrêt normal non acquis'
            finally:
                if proc.poll() is None:
                    proc.kill()  # uniquement le processus privé créé par ce témoin
                proc.wait(timeout=2)


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    p.add_argument('fixture', type=Path)
    p.add_argument('--child', type=Path)
    p.add_argument('--inject', action='store_true')
    a = p.parse_args()
    if a.child:
        child(a.fixture.resolve(), a.child, a.inject)
    else:
        case(a.fixture.resolve(), False)
        case(a.fixture.resolve(), True)
