#!/usr/bin/env python3
"""Prepare private copies only. Never publish, install, or change courant."""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import shutil
import subprocess

SOURCE = '2589c50f6bcdb556a13d8eb9eb88e19e19235098'
BUILD = f'rag3db-build-{SOURCE}-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF'
FILES = ('BUILD_ID', 'librag3db.so', 'rag3db.hpp', 'include/common/build_id.h',
         'libvector.rag3db_extension', 'LICENSE', 'NOTICE')


def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def require(ok, message):
    if not ok:
        raise ValueError(message)


def verify(root, expected_manifest=None):
    require(root.is_dir() and not root.is_symlink(), 'SDK root must be a real directory')
    manifest = root / 'sdk-manifest.json'
    require(manifest.is_file() and not manifest.is_symlink(), 'missing SDK manifest')
    if expected_manifest is not None:
        require(re.fullmatch('[a-f0-9]{64}', expected_manifest) is not None, 'invalid manifest pin')
        require(sha(manifest) == expected_manifest, 'SDK manifest digest differs from the external pin')
    data = json.loads(manifest.read_text())
    require(data['schema'] == 1 and data['build_id'] == BUILD and data['engine_source'] == SOURCE,
            'wrong engine identity')
    require(re.fullmatch('[a-f0-9]{40}', data['bridge_commit']) is not None, 'missing bridge commit pin')
    require(set(data['sha256']) == set(FILES), 'wrong SDK inventory')
    actual = set()
    for path in root.rglob('*'):
        require(not path.is_symlink(), f'symlink refused: {path.name}')
        if path.is_file():
            actual.add(path.relative_to(root).as_posix())
    require(actual == set(FILES) | {'sdk-manifest.json'}, 'extra or missing SDK files')
    for name in FILES:
        path = root / name
        require(path.is_file() and sha(path) == data['sha256'][name], f'SDK digest mismatch: {name}')
    require((root / 'BUILD_ID').read_text().strip() == BUILD, 'BUILD_ID text mismatch')
    require(f'"{BUILD}"' in (root / 'include/common/build_id.h').read_text(), 'header identity mismatch')
    return data


def prepare(sdk, repo, output, bridge):
    require(not output.exists(), 'output already exists: preserve it')
    require(re.fullmatch('[a-f0-9]{40}', bridge) is not None, 'bridge needs a full commit pin')
    helper = repo / 'extension/rag3weaver/scripts/rag3db_libs.py'
    spec = importlib.util.spec_from_file_location('rag3db_libs', helper)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    require(module.section(sdk / 'librag3db.so', '.rag3db_build_id') == BUILD,
            'engine ELF build identity mismatch')
    require(BUILD.encode() in (sdk / 'libvector.rag3db_extension').read_bytes(), 'vector build identity mismatch')
    inputs = {name: sdk / name for name in FILES if name not in ('LICENSE', 'NOTICE')}
    for name in ('LICENSE', 'NOTICE'):
        # Notices belong to the engine source, not to the current worktree.
        subprocess.run(['git', '-C', str(repo), 'cat-file', '-e', f'{SOURCE}:{name}'], check=True)
    for path in inputs.values():
        require(path.is_file() and not path.is_symlink(), f'missing or linked source file: {path.name}')
    output.mkdir(parents=True)
    for name, source in inputs.items():
        target = output / name
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, target)
    for name in ('LICENSE', 'NOTICE'):
        (output / name).write_bytes(subprocess.check_output(['git', '-C', str(repo), 'show', f'{SOURCE}:{name}']))
    requirements = {}
    for name in ('librag3db.so', 'libvector.rag3db_extension'):
        versions = subprocess.check_output(['readelf', '--version-info', str(output / name)], text=True)
        requirements[name] = sorted(set(re.findall(r'(?:GLIBCXX|GLIBC|CXXABI)_[0-9.]+', versions)))
    data = {'schema': 1, 'engine_source': SOURCE, 'build_id': BUILD, 'bridge_commit': bridge,
            'platform': 'linux-x86_64-gnu', 'producer_commit': subprocess.check_output(
                ['git', '-C', str(repo), 'rev-parse', 'HEAD'], text=True).strip(),
            'required_versions': requirements, 'sha256': {name: sha(output / name) for name in FILES}}
    (output / 'sdk-manifest.json').write_text(json.dumps(data, indent=2, sort_keys=True) + '\n')
    verify(output)
    return sha(output / 'sdk-manifest.json')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    prep = commands.add_parser('prepare')
    for name in ('sdk', 'repo', 'output'):
        prep.add_argument('--' + name, type=Path, required=True)
    prep.add_argument('--bridge-commit', required=True)
    check = commands.add_parser('verify')
    check.add_argument('sdk', type=Path)
    check.add_argument('--manifest-sha256', required=True)
    args = parser.parse_args()
    if args.command == 'prepare':
        print(prepare(args.sdk, args.repo, args.output, args.bridge_commit))
    else:
        print(json.dumps(verify(args.sdk, args.manifest_sha256), sort_keys=True))


if __name__ == '__main__':
    main()
