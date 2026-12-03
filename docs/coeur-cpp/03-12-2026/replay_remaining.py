"""Qualification remaining after the documented pause, on preserved C++ artifacts."""
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time
import xml.etree.ElementTree as ET

SOURCE = Path('/home/lucied/git_workspaces/coeur/01-12-2026-rejeu')
PIN = 'd443eade59ebb37e96837f7b5efddf5e026c383c'
ENGINE = 'rag3db-build-4fa6173db71ad5c002ca6418505c497b2f63accf-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF'
assert sys.argv[1:] in [[],['--e2e-only']], 'unknown scope'
ONLY_E2E = sys.argv[1:] == ['--e2e-only']
CAP = 7320 if ONLY_E2E else 10800
OUT = Path.home()/('.cache/rag3db-moteur-notes/rejeu/resume-20261203-pc-e2e' if ONLY_E2E else '.cache/rag3db-moteur-notes/rejeu/resume-20261203-pc')
BUILD = SOURCE/'build/release'
started = time.monotonic()
end = started + CAP - 70
process = None
first = None


def write(path, data):
    path.write_text(json.dumps(data, indent=2)+'\n')


def sha(path):
    h = hashlib.sha256()
    with path.open('rb') as f:
        while block := f.read(1024*1024):
            if time.monotonic() >= end:
                raise TimeoutError('hash deadline')
            h.update(block)
    return h.hexdigest()


def outcome(path):
    root = ET.parse(path).getroot()
    cases = list(root.iter('testcase'))
    if not cases or int(root.get('tests', '-1')) != len(cases):
        raise ValueError('empty or inconsistent suite')
    failed = [x.get('classname','')+'.'+x.get('name','') for x in cases
              if x.find('failure') is not None or x.find('error') is not None]
    skipped = [x.get('classname','')+'.'+x.get('name','') for x in cases
               if x.find('skipped') is not None or x.get('status') != 'run'
               or x.get('result') != 'completed']
    return {'cases':len(cases), 'failed':failed, 'skipped_or_not_run':skipped,
            'disabled':int(root.get('disabled','-1'))}


def finish():
    if process is None:
        return
    def exists():
        process.poll()
        try:os.killpg(process.pid,0);return True
        except ProcessLookupError:return False
    if exists():
        try:os.killpg(process.pid,signal.SIGTERM)
        except ProcessLookupError:pass
        stop_at=time.monotonic()+3
        while exists() and time.monotonic()<stop_at:time.sleep(.05)
        if exists():
            try:os.killpg(process.pid,signal.SIGKILL)
            except ProcessLookupError:pass
    process.wait(timeout=3)


def run_phase(label, env, cap):
    global process
    process = None
    directory = OUT/label
    directory.mkdir()
    command = [str(BUILD/'test/runner/e2e_test'), '--gtest_filter=*', '--gtest_color=no',
               '--gtest_fail_fast', '--gtest_output=xml:'+str(directory/'result.xml')]
    write(directory/'argv.json',command)
    write(directory/'env.json',env)
    baseline = set(cg.joinpath('cgroup.procs').read_text().split())
    begin = time.monotonic()
    code = None
    expired = False
    try:
        with (directory/'stdout.log').open('xb') as log:
            process = subprocess.Popen(command, cwd=OUT/'tmp', env=env, stdout=log,
                                       stderr=subprocess.STDOUT, start_new_session=True)
            code = process.wait(timeout=max(.01,min(cap,end-time.monotonic()-15)))
    except subprocess.TimeoutExpired:
        expired = True
        finish()
        code = process.returncode
    finally:
        finish()
        remaining = set(cg.joinpath('cgroup.procs').read_text().split())-baseline
        initial_remaining = sorted(remaining)
        for sig in [signal.SIGTERM,signal.SIGKILL]:
            for pid in remaining:
                fd = None
                try:
                    fd = os.pidfd_open(int(pid))
                    if ('0::'+cgname) in Path('/proc',pid,'cgroup').read_text().splitlines():
                        signal.pidfd_send_signal(fd,sig)
                except (ProcessLookupError,FileNotFoundError):
                    pass
                finally:
                    if fd is not None:os.close(fd)
            if remaining:time.sleep(.2)
            remaining = set(cg.joinpath('cgroup.procs').read_text().split())-baseline
        write(directory/'exit.json',{'code':code,'timeout':expired,'waited':process is not None and process.poll() is not None,
              'initial_remaining_phase_pids':initial_remaining,'remaining_phase_pids':sorted(remaining),'elapsed_s':time.monotonic()-begin})
    if expired or initial_remaining or remaining:
        raise RuntimeError(label+' timeout or descendants')
    result = outcome(directory/'result.xml')
    write(directory/'outcome.json',result)
    print(label+' '+json.dumps(result),flush=True)
    if code != 0 or result['failed'] or result['skipped_or_not_run'] or result['disabled'] != 0:
        raise RuntimeError(label+' non-green; no retry or next phase')


def stop(signum, frame):
    raise TimeoutError('outer watchdog requested stop')


signal.signal(signal.SIGTERM,stop)
assert not OUT.exists(), 'fresh receipt directory required'
OUT.mkdir()
(OUT/'tmp').mkdir()
try:
    cgname = next(x.split(':',2)[2] for x in Path('/proc/self/cgroup').read_text().splitlines() if x.startswith('0::'))
    cg = Path('/sys/fs/cgroup')/cgname.lstrip('/')
    limits = {n:(cg/n).read_text().strip() for n in ['memory.max','memory.swap.max','cpu.max']}
    write(OUT/'admission.json',{'cgroup':cgname,'limits':limits,'started_monotonic':started,'cap_s':CAP})
    assert limits['memory.max']=='34359738368' and limits['memory.swap.max']=='0'
    assert limits['cpu.max'].split()[0]!='max'
    actual = subprocess.check_output(['git','-C',str(SOURCE),'rev-parse','HEAD'],text=True,timeout=5).strip()
    assert actual==PIN
    assert not subprocess.check_output(['git','-C',str(SOURCE),'diff','--name-only','HEAD'],timeout=5)
    files = {'e2e':BUILD/'test/runner/e2e_test',
             'vector':SOURCE/'extension/vector/build/libvector.rag3db_extension',
             'header':BUILD/'src/include/common/build_id.h'}
    hashes = {n:sha(p) for n,p in files.items()}
    for name in ['e2e','vector']:
        assert ENGINE.encode() in files[name].read_bytes()
    assert ENGINE in files['header'].read_text()
    write(OUT/'artifact-pins.json',{'source':PIN,'engine_header':ENGINE,'files':{
        n:{'path':str(p),'sha256':hashes[n],'bytes':p.stat().st_size} for n,p in files.items()},
        'historical_green_receipts':str(Path.home()/'.cache/rag3db-moteur-notes/rejeu/passe-release-d443eade59')})
    env = {'PATH':'/usr/bin:/bin','HOME':str(OUT/'tmp'),'TMPDIR':str(OUT/'tmp'),
           'LANG':'C','LC_ALL':'C','TZ':'UTC','MAX_NUM_THREADS':'2','OMP_NUM_THREADS':'5','OPENBLAS_NUM_THREADS':'5'}
    if ONLY_E2E:
        previous = json.loads((Path.home()/'.cache/rag3db-moteur-notes/rejeu/resume-20261203-pc/vector/outcome.json').read_text())
        assert previous['cases']==75 and not previous['failed']
        assert previous['skipped_or_not_run']==['small.DISABLED_InstallOfficialExtension']
        write(OUT/'previous-vector-not-green.json',previous)
    else:
        run_phase('vector',dict(env,E2E_TEST_FILES_DIRECTORY=str(SOURCE/'extension/vector/test/test_files')),3600)
    run_phase('e2e',env,7200)
    for n,p in files.items():
        assert sha(p)==hashes[n]
except BaseException as exc:
    first={'type':type(exc).__name__,'message':str(exc),'retry':False}
    write(OUT/'first-refusal.json',first)
finally:
    finish()
    metrics={}
    if 'cg' in globals():
        for n in ['memory.events','memory.peak','memory.swap.peak','cpu.stat']:
            try:metrics[n]=(cg/n).read_text()
            except OSError:metrics[n]='unavailable'
    write(OUT/'final.json',{'first_refusal':first,'elapsed_s':time.monotonic()-started,
                          'metrics':metrics,'source_worktree_preserved':True})
    with (OUT/'summary.log').open('x') as log:
        log.write('source '+PIN+'\n')
        log.write('ROUGE\n' if first else ('VERT E2E ONLY; VECTOR ELIGIBILITY STILL OPEN\n' if ONLY_E2E else 'VERT REMAINING CPP SUITES ONLY\n'))
raise SystemExit(1 if first else 0)
