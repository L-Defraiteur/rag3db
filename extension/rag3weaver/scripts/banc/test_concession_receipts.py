import unittest
from concession_receipts import collect

class Receipts(unittest.TestCase):
    def data(self):
        return {'transcript':{'persisted':{'session':{'turns':[
            {'role':'tool','tool_call_id':'a','tool_name':'run_graph','content':'{"result":[]}'},
            {'role':'assistant','tool_calls':[{'id':'a','name':'run_graph','arguments':'{"backend":"stock","graph":"livre"}'}]}
        ]}}},'mailbox':[{'created_backend':'stock','manifest':'/private/stock/backend.json'}]}
    def test_pairs_by_id_not_position(self):
        r=collect(self.data(),'task-origin')
        self.assertEqual(r['receipts'][0]['call_id'],'a')
        self.assertEqual(r['receipts'][0]['backend_name'],'stock')
        self.assertEqual(r['receipts'][0]['response'],{'result':[]})
    def test_duplicate_id_refused(self):
        d=self.data(); d['transcript']['persisted']['session']['turns'].append(d['transcript']['persisted']['session']['turns'][1])
        with self.assertRaises(ValueError): collect(d,'task-origin')
    def test_unowned_backend_refused(self):
        d=self.data();d['mailbox']=[]
        with self.assertRaises(ValueError): collect(d,'task-origin')
    def test_missing_response_not_invented(self):
        d=self.data();d['transcript']['persisted']['session']['turns'].pop(0)
        r=collect(d,'task-origin');self.assertEqual(r['receipts'],[]);self.assertEqual(r['unanswered'],['a'])
    def test_origin_does_not_require_created_backend(self):
        d=self.data(); d['transcript']['persisted']['session']['turns'][1]['tool_calls'][0]['arguments']='{"graph":"livre"}'
        self.assertEqual(collect(d,'task-origin')['receipts'][0]['backend_id'],'task-origin')

if __name__=='__main__': unittest.main()
