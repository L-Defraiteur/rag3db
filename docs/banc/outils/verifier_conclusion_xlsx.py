#!/usr/bin/env python3
"""Read retained Banc receipts only; no host, browser, model or writes to receipts."""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import unittest


def visible_conclusion(proof):
    steps = [x for x in proof['mailbox'] if x.get('kind') == 'step_done']
    if len(steps) != 1:
        return False
    step = steps[0]
    done, text = step.get('done'), step.get('text')
    if not isinstance(done, str) or not done.strip() or not isinstance(text, str) or not text.strip():
        return False
    lines = [x.strip() for x in proof['dom']['text'].splitlines() if x.strip()]
    # TaskThread Conclusion: actor, visible head, source text (sr-only), report label.
    # This proves the retained text sequence, not a new DOM selector observation.
    expected = [step.get('name', 'équipier'), done.strip(), text.strip(), 'le compte rendu']
    return any(lines[i:i+4] == expected for i in range(len(lines)-3))


def accepted_closure(proof):
    mailbox = proof['mailbox']
    steps = [x for x in mailbox if x.get('kind') == 'step_done']
    ends = [x for x in mailbox if x.get('kind') == 'ended']
    requests = [x for x in mailbox if x.get('kind') == 'request']
    if len(steps) != 1 or len(ends) != 1 or len(requests) != 1:
        return False
    step, end, request = steps[0], ends[0], requests[0]
    prefix = request['id'].rsplit(':', 1)[0] + ':'
    return (step.get('succeeded') is True and step.get('remaining') == ''
            and step.get('from') == 'teammate' and end.get('from') == 'host'
            and end.get('text') == 'fait sans plan'
            and all(x['id'].startswith(prefix) for x in (step, end))
            and request['at'] <= step['at'] <= end['at']
            and mailbox.index(request) < mailbox.index(step) < mailbox.index(end)
            and proof['dom'].get('running') == 'false')


def controls(original):
    class Controls(unittest.TestCase):
        def test_visible_real_conclusion(self):
            self.assertTrue(visible_conclusion(original))
        def test_missing_conclusion_even_with_cell_and_accepted_end(self):
            p = copy.deepcopy(original)
            step = next(x for x in p['mailbox'] if x['kind'] == 'step_done')
            remove = {step['done'].strip(), step['text'].strip(), 'le compte rendu'}
            p['dom']['text'] = '\n'.join(x for x in p['dom']['text'].splitlines() if x.strip() not in remove)
            self.assertIn('attachment-witness-only', p['dom']['text'])
            self.assertFalse(visible_conclusion(p))
            self.assertTrue(accepted_closure(p))
        def test_word_step_done_does_not_replace_conclusion(self):
            p = copy.deepcopy(original)
            p['dom']['text'] = 'step_done\nattachment-witness-only\nl’équipier attend'
            self.assertFalse(visible_conclusion(p))
        def test_accepted_closure_independent(self):
            self.assertTrue(accepted_closure(original))
        def test_visible_conclusion_without_host_end_is_insufficient(self):
            p = copy.deepcopy(original)
            p['mailbox'] = [x for x in p['mailbox'] if x['kind'] != 'ended']
            self.assertTrue(visible_conclusion(p))
            self.assertFalse(accepted_closure(p))
        def test_failed_step_is_not_success(self):
            p = copy.deepcopy(original)
            next(x for x in p['mailbox'] if x['kind'] == 'step_done')['succeeded'] = False
            self.assertFalse(accepted_closure(p))
        def test_safety_stop_is_not_success(self):
            p = copy.deepcopy(original)
            next(x for x in p['mailbox'] if x['kind'] == 'ended')['text'] = '3 pas sans élément réussi'
            self.assertFalse(accepted_closure(p))
        def test_other_task_end_is_not_success(self):
            p = copy.deepcopy(original)
            next(x for x in p['mailbox'] if x['kind'] == 'ended')['id'] = 'other/task:99'
            self.assertFalse(accepted_closure(p))
    result = unittest.TextTestRunner(verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(Controls))
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('receipt', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    raw = args.receipt.read_bytes()
    proof = json.loads(raw)
    result = controls(proof)
    verdict = {'scope': 'offline retained text and mailbox; no native rerun',
               'receipt': str(args.receipt), 'receipt_sha256': hashlib.sha256(raw).hexdigest(),
               'visible_conclusion': visible_conclusion(proof),
               'accepted_closure': accepted_closure(proof),
               'controls': {'run': result.testsRun, 'failures': len(result.failures), 'errors': len(result.errors)},
               'historical_native_verdict': 'ROUGE unchanged; film14 preserved',
               'limitations': ['retained innerText, not DOM subtree/selector snapshot',
                               'no new browser, provider or native qualification']}
    with args.output.open('x') as out:
        json.dump(verdict, out, ensure_ascii=False, indent=2)
        out.write('\n')
    raise SystemExit(0 if result.wasSuccessful() and verdict['visible_conclusion'] and verdict['accepted_closure'] else 1)


if __name__ == '__main__':
    main()
