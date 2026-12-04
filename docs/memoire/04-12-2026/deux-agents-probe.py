"""Double de contrat, pas un hôte/TTY réel. Aucun import de code produit exécuté."""
import json
from pathlib import Path
import tempfile

ROOT = Path(__file__).resolve().parents[3]
code = json.loads((ROOT / 'extension/rag3weaver/templates/backends/code/backend.json').read_text())
memory = json.loads((ROOT / 'extension/rag3weaver/templates/backends/memory/backend.json').read_text())
with tempfile.TemporaryDirectory(prefix='memoire-double-') as tmp:
    root = Path(tmp)
    for name in ('p', 'q'):
        (root/name).mkdir()
    projects = {'projects': [{'id': name, 'name': name, 'repos': [str(root/name)], 'backends': []} for name in ('p', 'q')]}
    (root/'projects.json').write_text(json.dumps(projects))
    # Association explicite de double, PAS exécution de set_task_project ni résolution TTY.
    sessions = {'A': {'project': 'p'}, 'B': {'project': 'p'}, 'C': {'project': 'q'}}
    (root/'sessions.json').write_text(json.dumps(sessions))
    # État mémoire seedé par le harnais : PAS preuve d'un put_fiche agent A.
    fiche = {'name': 'synthetic-route', 'about': 'route synthétique', 'source': {'target': 'repo-p', 'revision': 'synthetic-r1', 'path': 'route.txt', 'lines': [1, 1]}}
    (root/'memory-double.json').write_text(json.dumps({'p': [fiche], 'q': []}))
    reopened = json.loads((root/'sessions.json').read_text())['B']
    assert reopened['project'] == sessions['A']['project'] != sessions['C']['project']
    print('DOUBLE association explicite persistée : A/B=p, C=q ; résolution racine réelle NON QUALIFIÉE', flush=True)
    offered = sorted(code.get('tools', {}))
    imports = code.get('imports', [])
    print(json.dumps({'source': '49968245', 'B_manifest_tools': offered, 'B_imports': imports, 'memory_has_get_fiche': 'get_fiche' in memory.get('tools', {})}, ensure_ascii=False), flush=True)
    # Aucun ajout d'outil par le double ; pas de contournement par appel hôte direct.
    assert 'get_fiche' in offered or any('get_fiche' in i.get('tools', []) for i in imports), 'PREMIER ROUGE : get_fiche absent du manifeste code et de ses imports ; B ne peut pas appeler le lecteur mémoire via ce contrat'
    raise AssertionError('Arrêt obligatoire : étendre uniquement après diagnostic du premier maillon')
