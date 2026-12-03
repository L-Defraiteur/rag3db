"""Join actual persisted product calls; no callback observations or model calls.

This produces receipts, NOT a verdict, a backend lookup authority, or a semantic
choice of probes. Named backends retain mailbox provenance, not an invented ID.
"""
import argparse
import hashlib
import json
from pathlib import Path


def collect(evidence, origin_backend_id):
    if not isinstance(origin_backend_id, str) or not origin_backend_id:
        raise ValueError('actual origin backend ID is required')
    turns = evidence['transcript']['persisted']['session']['turns']
    created = {}
    for item in evidence.get('mailbox', []):
        name, manifest = item.get('created_backend'), item.get('manifest')
        if name and manifest:
            if name in created and created[name] != manifest:
                raise ValueError('conflicting created backend provenance')
            created[name] = manifest
    calls, responses = {}, {}
    for turn in turns:
        for call in turn.get('tool_calls') or []:
            key = call['id']
            if key in calls:
                raise ValueError('duplicate call ID: ' + key)
            calls[key] = call
        if turn.get('role') == 'tool':
            key = turn['tool_call_id']
            if key in responses:
                raise ValueError('duplicate response ID: ' + key)
            responses[key] = turn
    receipts = []
    for key, call in calls.items():
        if key not in responses:
            continue
        turn = responses[key]
        if turn.get('tool_name') and turn['tool_name'] != call['name']:
            raise ValueError('response tool differs from call: ' + key)
        args = call['arguments']
        if isinstance(args, str):
            args = json.loads(args)
        if not isinstance(args, dict):
            raise ValueError('tool arguments must be an object')
        name = args.get('backend')
        if name is not None and name not in created:
            raise ValueError('named backend lacks host creation receipt: ' + str(name))
        raw = turn['content']
        try:
            response = json.loads(raw)
        except (ValueError, TypeError):
            response = raw
        receipts.append({'call_id': key, 'tool': call['name'], 'arguments': args,
            'backend_id': origin_backend_id if name is None else None,
            'backend_name': name, 'created_manifest': created.get(name),
            'origin': 'agent_tool_receipt', 'response': response,
            'raw_response': raw, 'response_at_ms': turn.get('at_ms')})
    return {'receipts': receipts, 'unanswered': sorted(set(calls)-set(responses)),
        'unmatched_responses': sorted(set(responses)-set(calls)),
        'named_backend_id_resolution_required': any(r['backend_name'] for r in receipts),
        'product_verdict_injected': False}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--evidence', type=Path, required=True)
    parser.add_argument('--origin-backend-id', required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    raw = args.evidence.read_bytes()
    result = collect(json.loads(raw), args.origin_backend_id)
    result['evidence_sha256'] = hashlib.sha256(raw).hexdigest()
    args.output.write_text(json.dumps(result, indent=2, ensure_ascii=False)+'\n')

if __name__ == '__main__':
    main()
