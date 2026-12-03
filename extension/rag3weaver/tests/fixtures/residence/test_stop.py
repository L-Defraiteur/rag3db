#!/usr/bin/env python3
"""L’arrêt de la fixture reste effectif même pendant Thread.start.

Deux seuls processus privés, ports éphémères, aucun service installé contacté.
L’injection force la fenêtre observée dans le traceback du 3 décembre.
"""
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


def child(fixture, journal, inject, loading_gate):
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
    if loading_gate:
        sys.argv += ['--liberer-chargement', str(journal.with_name('not-released'))]
    runpy.run_path(str(fixture), run_name='__main__')


def case(fixture, inject, loading_gate=False):
    with tempfile.TemporaryDirectory(prefix='activation-stop-witness-') as td:
        root = Path(td)
        with (root/'stdout').open('w+') as out, (root/'stderr').open('w+') as err:
            proc = subprocess.Popen([sys.executable, __file__, str(fixture), '--child',
                                     str(root/'events'), *(['--inject'] if inject else []),
                                     *(['--loading-gate'] if loading_gate else [])],
                                    stdout=out, stderr=err)
            try:
                due = time.monotonic()+4
                address = None
                while time.monotonic() < due and proc.poll() is None:
                    out.seek(0)
                    for line in out.read().splitlines():
                        if line.startswith('adresse liée : '):
                            address = line.split(' : ', 1)[1]
                    if address or (loading_gate and (root/'events').exists() and
                                   'chargement_attente' in (root/'events').read_text()):
                        break
                    time.sleep(.01)
                assert address or loading_gate and (root/'events').exists(), 'fixture non prête'
                if inject:
                    try:
                        urllib.request.urlopen('http://'+address+'/sante', timeout=1).read()
                    except Exception:
                        pass  # le résultat HTTP n'est pas le juge de ce témoin
                else:
                    proc.send_signal(signal.SIGTERM)
                try:
                    rc = proc.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    rc = None
                err.seek(0)
                stderr = err.read()
                events = (root/'events').read_text()
                parsed_events = [json.loads(line) for line in events.splitlines()]
                result = dict(injected=inject, loading_gate=loading_gate, exited=rc is not None, rc=rc,
                              arrete='"event": "arrete"' in events,
                              marker='WITNESS_SIGTERM_IN_ACQUIRE_RESTORE' in stderr,
                              unlocked='RuntimeError: release unlocked lock' in stderr,
                              stderr=stderr, events=events)
                print(json.dumps(result, ensure_ascii=False), flush=True)
                if inject:
                    assert result['marker'], 'fenêtre discriminante non exercée'
                assert rc == 0, 'la fixture doit sortir avant la borne, y compris dans la fenêtre injectée'
                assert result['arrete'], 'événement final absent'
                assert parsed_events[-1]['event'] == 'arrete', 'arrete doit être le dernier événement'
                assert sum(e['event'] == 'arrete' for e in parsed_events) == 1, 'arrêt final unique'
                if loading_gate:
                    assert not any(e['event'] == 'pret' for e in parsed_events), 'gate non respectée'
                assert not Path(f'/proc/{proc.pid}').exists(), 'processus survivant ou non récolté'
            finally:
                if proc.poll() is None:
                    proc.kill()  # uniquement le processus privé créé par ce témoin
                proc.wait(timeout=2)


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    p.add_argument('fixture', nargs='?', type=Path, default=Path(__file__).with_name('fournisseur.py'))
    p.add_argument('--child', type=Path)
    p.add_argument('--inject', action='store_true')
    p.add_argument('--loading-gate', action='store_true')
    a = p.parse_args()
    if a.child:
        child(a.fixture.resolve(), a.child, a.inject, a.loading_gate)
    else:
        case(a.fixture.resolve(), False)
        case(a.fixture.resolve(), True)
        case(a.fixture.resolve(), False, loading_gate=True)
        print("VERT fixture stop 3/3 — sortie bornée, événement final unique, aucun survivant")
