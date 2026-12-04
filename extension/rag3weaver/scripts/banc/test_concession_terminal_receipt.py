import copy
import unittest
from concession_terminal_receipt import read_receipt, ReceiptError

class Receipts(unittest.TestCase):
    def setUp(self):
        self.t={'source':'/private/task-chat.json','persisted':{'manifest':'/private/task/backend.json'},'turns':[
            {'role':'user','at_ms':10},
            {'role':'assistant','at_ms':11,'tool_calls':[{'id':'call-a','name':'step_done','arguments':'{"succeeded":false}'}]},
            {'role':'tool','at_ms':12,'tool_call_id':'call-a','tool_name':'step_done','content':'{"ok":true,"step":1,"succeeded":false}'},
            {'role':'user','at_ms':13}]}
    def read(self,t=None):
        return read_receipt(t or self.t,step=1,tool_call_id='call-a',tool_name='step_done')
    def test_accepted_false_survives_next_step_and_is_not_success(self):
        r=self.read();self.assertTrue(r['accepted']);self.assertFalse(r['succeeded']);self.assertFalse(r['successful_closure'])
        self.assertEqual(r['identity']['step'],1);self.assertEqual(r['identity']['assistant_at_ms'],11)
    def test_absence(self):
        del self.t['turns'][2]
        with self.assertRaises(ReceiptError):self.read()
    def test_wrong_call_id(self):
        self.t['turns'][2]['tool_call_id']='another'
        with self.assertRaises(ReceiptError):self.read()
    def test_wrong_tool(self):
        self.t['turns'][2]['tool_name']='notify_user'
        with self.assertRaises(ReceiptError):self.read()
    def test_same_id_other_step_refused(self):
        self.t['turns'].insert(2,{'role':'user','at_ms':12})
        with self.assertRaises(ReceiptError):self.read()
    def test_duplicate_response_refused(self):
        self.t['turns'].insert(3,copy.deepcopy(self.t['turns'][2]))
        with self.assertRaises(ReceiptError):self.read()
    def test_body_step_mismatch_refused(self):
        self.t['turns'][2]['content']='{"ok":true,"step":2,"succeeded":false}'
        with self.assertRaises(ReceiptError):self.read()
    def test_success_not_invented_for_argument_mismatch(self):
        self.t['turns'][2]['content']='{"ok":true,"step":1,"succeeded":true}'
        with self.assertRaises(ReceiptError):self.read()

if __name__=='__main__':unittest.main()
