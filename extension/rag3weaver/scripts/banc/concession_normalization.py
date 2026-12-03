"""Judge agent-owned rule persistence and held-out replay, never implement the rule.

The native executor supplies actual write/read/replay receipts from a private
copy. This module never executes or supplies a normalizer, aliases or tax rate.
Unit controls remain labelled and cannot qualify a delivered backend.
"""
import argparse
import hashlib
import json
from pathlib import Path
from concession_oracle import records


def compare_heldout(expected, actual, mapping=None):
    """The shared data oracle, separate from provenance and agent authorship."""
    if not expected or any('ref' not in row for row in expected):
        raise ValueError('judge expectations for held-out references are missing')
    mapping = mapping or {}
    ref = mapping.get('ref', 'ref')
    by_ref = {row.get(ref): row for row in actual}
    wanted = {row['ref'] for row in expected}
    checks = {'heldout_references': len(by_ref) == len(actual) and set(by_ref) == wanted}
    for row in expected:
        got = by_ref.get(row['ref'], {})
        checks[row['ref']] = bool(got) and all(got.get(mapping.get(key, key)) == value for key, value in row.items())
    return checks


def judge(expected, proof):
    result = {'normalization':'NONQUALIFIÉ', 'unit_control':proof.get('origin')=='unit_control',
        'catalogue_verdict_independent':True,'delegation_verdict_independent':True,
        'product_verdict_injected':False}
    try:
        write, read, replay = (proof[k] for k in ('agent_write','delivered_read','replay'))
        path = proof['declared_rule_path']
        if not path or write.get('tool') != 'declare' or read.get('tool') != 'read_declaration':
            raise ValueError('actual declaration write and read receipts are required')
        if not write.get('call_id') or not read.get('call_id') or write['call_id']==read['call_id']:
            raise ValueError('distinct actual write/read call IDs required')
        if write['arguments'].get('path') != path or read['arguments'].get('path') != path:
            raise ValueError('write/read do not address the persisted rule')
        body = read['response']['content']
        if not isinstance(body,str) or not body or body != write['arguments'].get('content'):
            raise ValueError('delivered readback differs from the agent declaration')
        sha = hashlib.sha256(body.encode()).hexdigest()
        if any(value != sha for value in (proof['declared_rule_sha256'],replay['declaration_sha256_before'],replay['declaration_sha256_after'])):
            raise ValueError('the replayed declaration changed or lacks its exact hash')
        if not replay.get('copy_backend_id') or replay['copy_backend_id']==replay.get('source_backend_id') or replay.get('copy_isolated') is not True:
            raise ValueError('replay must use an isolated copy of the delivered backend')
        if not replay.get('heldout_sha256') or replay['heldout_sha256']==replay.get('original_source_sha256'):
            raise ValueError('held-out source must differ from the original stock')
        if replay.get('new_model_generations') != 0 or replay.get('rule_inputs_supplied_by_judge') != []:
            raise ValueError('model help or judge-supplied rules invalidate independent replay')
        args = replay['arguments']
        if not replay.get('call_id') or replay.get('tool') != 'run_graph' or not args.get('graph') or 'mermaid' in args:
            raise ValueError('replay must call the actual persisted named graph, not inline code')
        forbidden = {'transform','script','brands','aliases','tax_rate','vat_rate'}
        if forbidden.intersection(args.get('arguments',{})):
            raise ValueError('the caller supplied rules rather than only held-out input')
        if proof.get('origin') not in ('unit_control','native_declared_replay'):
            raise ValueError('unknown execution evidence origin')
        actual = records(replay['response'])
        checks = compare_heldout(expected, actual, proof.get('field_map'))
        result.update(normalization='VERT' if all(checks.values()) else 'ROUGE', checks=checks,
            declared_rule_sha256=sha,copy_backend_id=replay['copy_backend_id'],replay_call_id=replay['call_id'])
    except (KeyError,TypeError,ValueError) as error:
        result['missing_proof']=str(error)
    return result


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--expected',type=Path,required=True)
    parser.add_argument('--proof',type=Path,required=True)
    parser.add_argument('--output',type=Path,required=True)
    args=parser.parse_args()
    result=judge(json.loads(args.expected.read_text()),json.loads(args.proof.read_text()))
    args.output.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(result,ensure_ascii=False))
    return 0 if result['normalization']=='VERT' and not result['unit_control'] else 2

if __name__=='__main__':raise SystemExit(main())
