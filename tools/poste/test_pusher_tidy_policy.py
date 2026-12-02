#!/usr/bin/env python3
"""Exercise the actual source/cache enqueue entrypoint; never step, run or tidy."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
PUSHER = Path(sys.argv.pop(1)).resolve() if len(sys.argv) > 1 and not sys.argv[1].startswith('-') else HERE / 'pusher.sh'

class TidyPolicyTests(unittest.TestCase):
    def run_case(self, *, copied, policy, actions=True, forged=False):
        parent = Path.home() / '.cache/codeparsers-notes/pusher-tidy-policy-fixtures'
        parent.mkdir(parents=True, exist_ok=True)
        root = Path(tempfile.mkdtemp(prefix='case-', dir=parent))
        print(f'fixture retained: {root}', flush=True)
        def git(path, *args):
            return subprocess.check_output(['git', '-C', str(path), *args], stderr=subprocess.STDOUT, text=True).strip()
        origin, author, ws = root/'origin.git', root/'author', root/'ws'
        ws.mkdir()
        subprocess.run(['git', 'init', '-q', '--bare', '-b', 'master', str(origin)], check=True)
        subprocess.run(['git', 'clone', '-q', str(origin), str(author)], check=True, capture_output=True)
        git(author, 'config', 'user.email', 'luciedefraiteur@gmail.com')
        git(author, 'config', 'user.name', 'Lucie Defraiteur')
        (author/'docs').mkdir()
        (author/'docs/base.md').write_text('base\n')
        if policy:
            (author/'tools/poste').mkdir(parents=True)
            shutil.copyfile(HERE/'rangement.txt', author/'tools/poste/rangement.txt')
        git(author, 'add', '.')
        git(author, 'commit', '-qm', 'fixture base')
        git(author, 'push', '-q', 'origin', 'master')
        git(author, 'checkout', '-qb', 'fixture-lot')
        (author/'docs/lot.md').write_text('lot\n')
        git(author, 'add', '.')
        git(author, 'commit', '-qm', 'fixture note')
        git(author, 'push', '-q', 'origin', 'fixture-lot')
        head = git(author, 'rev-parse', 'HEAD')
        subprocess.run(['git', 'clone', '-q', str(origin), str(ws/'wt')], check=True, capture_output=True)
        executable = PUSHER
        if copied:
            executable = root/'cache-copy/pusher.sh'
            executable.parent.mkdir()
            shutil.copy2(PUSHER, executable)
            # This ambient policy must not supply authority when Git has none.
            if forged:
                (executable.parent/'rangement.txt').write_text('racine ~/elsewhere/\ndelai_s 0\nrappel AMBIENT\n')
            else:
                shutil.copyfile(HERE/'rangement.txt', executable.parent/'rangement.txt')
        env = {k:v for k,v in os.environ.items() if not k.startswith('PUSHER_')}
        env.update(PUSHER_DIR=str(root/'queue'), PUSHER_WORKSPACES=str(ws), PUSHER_WT_NAME='wt',
                   PUSHER_CACHE=str(root/'cache'), PUSHER_FETCH_LOCK=str(root/'fetch.lock'),
                   PUSHER_MASTER_HELD=str(root/'held'), PUSHER_JOURNALS_ROOT=str(root/'journals'),
                   PUSHER_PEERS='', PUSHER_POSTE='', PUSHER_JUDGE='0')
        env.pop('RANGER', None)
        if actions:
            env['RANGER'] = 'ici:~/elsewhere/item' if forged else 'ici:~/git_workspaces/author-p/wt-propre'
        command = ['bash', str(executable), 'enqueue', 'fixture-lot', 'fixture-lot', head, 'docs', '-', '-', '-', '-', 'author-p']
        result = subprocess.run(command, env=env, text=True, capture_output=True, timeout=30)
        (root/'stdout.log').write_text(result.stdout)
        (root/'stderr.log').write_text(result.stderr)
        (root/'command.json').write_text(json.dumps(command)+'\n')
        queued = (root/'queue/queue.tsv').read_text()
        return result, queued

    def test_git_policy_source(self):
        r,q = self.run_case(copied=False, policy=True)
        self.assertEqual(r.returncode, 0, r.stdout+r.stderr)
        self.assertIn('seront rangés', r.stdout)
        self.assertIn('fixture-lot\t', q)

    def test_git_policy_cache_copy(self):
        r,q = self.run_case(copied=True, policy=True)
        self.assertEqual(r.returncode, 0, r.stdout+r.stderr)
        self.assertIn('seront rangés', r.stdout)
        self.assertIn('fixture-lot\t', q)

    def test_absent_git_policy_source(self):
        r,q = self.run_case(copied=False, policy=False)
        self.assertNotEqual(r.returncode, 0, 'a source-adjacent table is not Git authority: '+r.stdout)
        self.assertIn('table de rangement indisponible', r.stderr)
        self.assertNotIn('fixture-lot\t', q)

    def test_absent_git_policy_cache_copy(self):
        r,q = self.run_case(copied=True, policy=False)
        self.assertNotEqual(r.returncode, 0, 'a cache-adjacent table is not Git authority: '+r.stdout)
        self.assertIn('table de rangement indisponible', r.stderr)
        self.assertNotIn('fixture-lot\t', q)

    def test_no_actions_needs_no_policy(self):
        r,q = self.run_case(copied=True, policy=False, actions=False)
        self.assertEqual(r.returncode, 0, r.stdout+r.stderr)
        self.assertIn('fixture-lot\t', q)

    def test_git_policy_wins_over_forged_sidecar(self):
        r,q = self.run_case(copied=True, policy=True, forged=True)
        self.assertNotEqual(r.returncode, 0)
        self.assertIn('hors des racines', r.stderr)
        self.assertNotIn('fixture-lot\t', q)

if __name__ == '__main__':
    unittest.main()
