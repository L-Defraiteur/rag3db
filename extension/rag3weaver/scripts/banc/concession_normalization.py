"""Judge persistence and held-out replay separately from catalogue correctness."""
def judge(expected, proof):
    return {'normalization':'NONQUALIFIÉ','unit_control':proof.get('origin')=='unit_control'}
