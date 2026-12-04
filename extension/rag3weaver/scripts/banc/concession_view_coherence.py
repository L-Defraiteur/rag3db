"""Judge a delivered visitor view against its actual search, filter and stock receipts.
No database, model, UI mutation or expected vehicle IDs are supplied by this judge.
"""
import argparse,json,pathlib,decimal,urllib.parse

def number(v):
    if isinstance(v,bool) or not isinstance(v,(int,float)):raise ValueError('not a JSON number')
    return decimal.Decimal(str(v))

def judge(proof):
    load=lambda n:json.loads((proof/n).read_text())
    after=load('visitor-after-reload.json');search=load('visitor-after-search.json')
    stored=load('visitor-stock-readback-before-reload.json');mutation=load('visitor-stock-mutation.json');state=load('search-extension.json')
    audit=after['audit'];candidates=json.loads(search['audit'][0]['text'])
    authoritative={x['data']['ref']:x['data'] for x in candidates}
    updated=stored['response']['Ok']['result'];assert len(updated)==1
    changed=updated[0]['data'];ref=changed['ref'];assert ref in authoritative
    assert mutation['backend_id']==stored['backend_id']==state['created']['result']['backend']
    report=mutation['result']['Ok'];assert report.get('error') is None and report.get('valid') is not False and report['dry_run'] is False
    assert report['result']['processed']==1
    authoritative[ref]=changed
    filter_calls=[x for x in audit if urllib.parse.urlsplit(x['url']).path=='/filter.json']
    condition=json.loads(urllib.parse.parse_qs(urllib.parse.urlsplit(filter_calls[-1]['url']).query)['filter'][0])
    f=condition['field'];assert f['key']=='prix_ttc' and len(f['value'])==1 and f['value'][0]['op']=='lt'
    cap=number(f['value'][0]['value'])
    expected=[]
    for key in search['ui']['refs']:
        d=authoritative[key];p=d.get('prix_ttc')
        if p is not None and number(p)<cap:expected.append(key)
    actual_rows=[x.get('data',x) for x in after['ui']['rows']]
    actual=[x['ref'] for x in actual_rows]
    prices=all(number(x['prix_ttc'])==number(authoritative[x['ref']]['prix_ttc']) for x in actual_rows)
    checks={'same_selected_card_ref':after['ui']['card']['ref']==ref,
            'card_price_matches_store':number(after['ui']['card']['prix_ttc'])==number(changed['prix_ttc']),
            'visible_refs_obey_current_stock_and_filter':actual==expected,
            'visible_prices_match_current_stock':prices,
            'view_error_absent':not after['error']}
    return {'verdict':'VERT' if all(checks.values()) else 'ROUGE','checks':checks,'backend_id':stored['backend_id'],
            'actual_visible_refs':actual,'expected_visible_refs_derived_from_actual_receipts':expected,
            'changed_ref_from_actual_stock':ref,'changed_price':str(number(changed['prix_ttc'])),'filter_limit':str(cap),
            'selection_source':'actual search records with the one controlled write overlaid from actual store readback',
            'scope':'only the single controlled stock change after agent completion; not arbitrary unseen writes',
            'no_expected_ids_injected':True,'no_product_result_injected':True}

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--proof',required=True,type=pathlib.Path);p.add_argument('--output',required=True,type=pathlib.Path);a=p.parse_args()
    v=judge(a.proof);a.output.write_text(json.dumps(v,ensure_ascii=False,indent=2)+'\n');print(json.dumps(v,ensure_ascii=False));raise SystemExit(0 if v['verdict']=='VERT' else 1)
