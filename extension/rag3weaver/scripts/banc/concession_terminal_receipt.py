"""Read scoped persisted step/tool receipts, never only the next model input.

Step is the 1-based user boundary in this persisted task transcript, not a
provider run ID. It is checked against the host step returned by step_done.
"""
import json

class ReceiptError(ValueError):
    pass

def read_receipt(transcript, *, step, tool_call_id, tool_name):
    if tool_name != 'step_done' or type(step) is not int or step < 1:
        raise ReceiptError('unsupported terminal tool or invalid step')
    source = transcript.get('source')
    manifest = transcript.get('persisted', {}).get('manifest')
    if not source or not manifest:
        raise ReceiptError('unscoped transcript')
    turns = transcript['turns']
    users = [i for i,t in enumerate(turns) if t.get('role') == 'user']
    if step > len(users):
        raise ReceiptError('step absent')
    start = users[step-1]
    end = users[step] if step < len(users) else len(turns)
    calls = [(i,c) for i in range(start+1,end) if turns[i].get('role') == 'assistant'
             for c in turns[i].get('tool_calls', []) if c.get('id') == tool_call_id]
    if len(calls) != 1 or calls[0][1].get('name') != tool_name:
        raise ReceiptError('missing, ambiguous or wrong assistant call')
    ci,call = calls[0]
    responses = [(i,turns[i]) for i in range(start+1,end) if turns[i].get('role') == 'tool'
                 and turns[i].get('tool_call_id') == tool_call_id]
    if len(responses) != 1:
        raise ReceiptError('missing or ambiguous response in selected step')
    ri,response = responses[0]
    if ri <= ci or response.get('tool_name') != tool_name:
        raise ReceiptError('wrong response order or tool')
    if not isinstance(turns[ci].get('at_ms'), int) or not isinstance(response.get('at_ms'), int):
        raise ReceiptError('missing persisted occurrence timestamps')
    if response['at_ms'] < turns[ci]['at_ms']:
        raise ReceiptError('response precedes call')
    args = json.loads(call['arguments'])
    body = json.loads(response['content'])
    if body.get('step') != step or type(body.get('ok')) is not bool:
        raise ReceiptError('host step or acceptance missing/mismatched')
    if type(args.get('succeeded')) is not bool or type(body.get('succeeded')) is not bool:
        raise ReceiptError('explicit result missing')
    if body['succeeded'] != args['succeeded']:
        raise ReceiptError('result disagrees with requested closure')
    return {'identity': {'transcript':source,'manifest':manifest,'step':step,
                         'user_at_ms':turns[start].get('at_ms'),'assistant_index':ci,
                         'assistant_at_ms':turns[ci]['at_ms'],'response_index':ri,
                         'response_at_ms':response['at_ms'],'tool_call_id':tool_call_id,'tool_name':tool_name},
            'call':call,'response':response,'accepted':body['ok'],'succeeded':body['succeeded'],
            'successful_closure':body['ok'] and body['succeeded'],
            'host_run_ended':'NOT_INFERRED_FROM_STEP_RECEIPT'}

if __name__ == '__main__':
    import argparse
    import pathlib
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('retained',type=pathlib.Path);p.add_argument('--step',required=True,type=int)
    p.add_argument('--tool-call-id',required=True);p.add_argument('--output',required=True,type=pathlib.Path)
    a=p.parse_args();raw=a.retained.read_bytes();data=json.loads(raw)
    result=read_receipt(data['observation']['transcript'],step=a.step,tool_call_id=a.tool_call_id,tool_name='step_done')
    import hashlib
    result['input_sha256']=hashlib.sha256(raw).hexdigest()
    a.output.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
