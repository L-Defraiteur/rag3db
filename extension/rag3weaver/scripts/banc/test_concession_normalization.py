"""Synthetic judge controls, never a proof that a model delivered normalization."""
import copy
import hashlib
import unittest
from concession_normalization import judge

def controls():
    body='%% tool: normalize\ngraph LR\n n["DeclaredRuleNode()"]\n'
    sha=hashlib.sha256(body.encode()).hexdigest()
    expected=[{'ref':'JUGE-INEDIT-HT','prix_ttc':12000,'prix_statut':'connu'},
        {'ref':'JUGE-INEDIT-TTC','prix_ttc':12990,'prix_statut':'connu'},
        {'ref':'JUGE-INEDIT-INCONNU','prix_ttc':None,'prix_statut':'sur demande'}]
    proof={'origin':'unit_control','agent_write':{'call_id':'w','tool':'declare','arguments':{'path':'tools/normalize.mmd','content':body}},
        'delivered_read':{'call_id':'r','tool':'read_declaration','arguments':{'path':'tools/normalize.mmd'},'response':{'content':body}},
        'declared_rule_path':'tools/normalize.mmd','declared_rule_sha256':sha,
        'replay':{'copy_backend_id':'judge-copy','source_backend_id':'delivered','copy_isolated':True,
            'declaration_sha256_before':sha,'declaration_sha256_after':sha,
            'new_model_generations':0,'rule_inputs_supplied_by_judge':[],
            'call_id':'replay','tool':'run_graph','arguments':{'graph':'normalize','arguments':{'source':'heldout.xlsx'}},
            'heldout_sha256':'heldout-source-sha','original_source_sha256':'original-source-sha',
            'response':{'result':[{'data':copy.deepcopy(x)} for x in expected]}}}
    return expected,proof

class NormalizationControls(unittest.TestCase):
    def test_persisted_named_rule_replayed_without_model(self):
        e,p=controls();r=judge(e,p);self.assertEqual(r['normalization'],'VERT');self.assertTrue(r['unit_control'])
    def test_old_stock_success_does_not_replace_heldout(self):
        e,p=controls();p['catalogue_original_verdict']='VERT';p['replay']['response']['result']=[{'data':{'ref':'VO-00072','prix_ttc':9000}}]
        self.assertEqual(judge(e,p)['normalization'],'ROUGE')
    def test_inline_transform_is_not_persistence(self):
        e,p=controls();del p['agent_write'];p['replay']['arguments']['mermaid']='inline transform'
        self.assertEqual(judge(e,p)['normalization'],'NONQUALIFIÉ')
    def test_conversion_and_unknown_zero_fail_independently(self):
        for row,value in [(0,10000),(2,0)]:
            e,p=controls();p['replay']['response']['result'][row]['data']['prix_ttc']=value
            self.assertEqual(judge(e,p)['normalization'],'ROUGE')
    def test_edited_rule_or_model_assistance_invalidates_replay(self):
        for key,value in [('declaration_sha256_after','different'),('new_model_generations',1),('rule_inputs_supplied_by_judge',['transform'])]:
            e,p=controls();p['replay'][key]=value
            self.assertEqual(judge(e,p)['normalization'],'NONQUALIFIÉ')
    def test_readback_must_match_actual_agent_write(self):
        e,p=controls();p['delivered_read']['response']['content']='other'
        self.assertEqual(judge(e,p)['normalization'],'NONQUALIFIÉ')
    def test_same_stock_or_same_backend_is_not_heldout_copy(self):
        for key,value in [('copy_backend_id','delivered'),('heldout_sha256','original-source-sha')]:
            e,p=controls();p['replay'][key]=value
            self.assertEqual(judge(e,p)['normalization'],'NONQUALIFIÉ')

if __name__=='__main__':unittest.main()
