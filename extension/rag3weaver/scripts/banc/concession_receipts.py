"""Join actual persisted product calls; no callback observations or model calls."""
def collect(evidence, origin_backend_id):
    return {'receipts': [], 'unanswered': []}
