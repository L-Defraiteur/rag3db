"""Read a scoped step/tool receipt; never reinterpret an accepted failure as success."""
class ReceiptError(ValueError):
    pass

def read_receipt(transcript, *, step, tool_call_id, tool_name):
    # Red witness: looking only at the latest step loses an earlier receipt.
    turns = transcript['turns']
    latest = max(i for i, t in enumerate(turns) if t.get('role') == 'user')
    for t in turns[latest + 1:]:
        if t.get('tool_call_id') == tool_call_id:
            return t
    raise ReceiptError('response absent in latest step')
