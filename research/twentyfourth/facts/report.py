"""Summarize full-evidence model, verify independent totals and separate masks."""
from collections import defaultdict,Counter
from pathlib import Path
import csv
O=Path(__file__).resolve().parents[2]
def rows(path):
    with open(path) as file: yield from csv.DictReader(file,delimiter='\t')
def summary():
    cohort=defaultdict(Counter)
    records={}
    for r in rows('model.tsv'):
        fam=r.pop('family'); name=r.pop('name'); width=r.pop('width')
        assert width in ('short','medium','long','all')
        record=Counter({k:int(v) for k,v in r.items()})
        assert name not in records
        records[name]=fam,width,record
        assert record['candidates']==sum(record[k] for k in ('direct','positive','negative','wide'))
        assert record['rejected']+record['wins']==record['candidates']
        if fam not in ('software','books','vocab'):cohort['ordinary',width]+=record
        if fam in ('west','confirm','hold'):cohort['mixed',width]+=record
        else:cohort[fam,width]+=record
    assert len(records)==461
    for fam,sub in [('software','tenth/held'),('books','eleventh/books/fixed'),('vocab','twelfth/vocabulary/prepared')]:
        checked=0
        for r in rows(O/sub/'reference.tsv'):
            name=r['case'].removeprefix('external/')
            if name not in records:continue
            f,w,c=records[name]
            assert f==fam
            expected=tuple(map(int,(r['docs'],r['matching_docs'],r['hits'])))
            assert (c['docs'],c['docs']-c['miss'],c['wins'])==expected,(name,c,expected)
            checked+=1
        assert checked==sum(f==fam for f,w,c in records.values())
        print(fam,checked,'archived hit and document totals verified')
    masks={r['name']:int(r['masks']) for r in rows(O/'eleventh/structure/rows.tsv')}
    cols='sets docs partial ready candidates fan rejected miss touched_miss candidate_miss wins old_steps new_steps'.split()
    print('group width',*cols,'saved% extra_memory_B')
    for (group,width),c in sorted(cohort.items()):
        print(group,width,*(c[k] for k in cols),f"{1.-c['new_steps']/c['old_steps']:.2%}" if c['old_steps'] else 'NA',8*c['slots'])
    # This is an exposure classification, not a dispatch oracle.
    by_api=defaultdict(Counter)
    controls=defaultdict(Counter)
    for r in rows(O/'twentysecond/paths/weights.tsv'):
        _,name,api=r['cell'].split('/')
        if api.startswith('batch'): continue
        family,width,c=records[name]
        assert c['docs']==int(r['units'])
        by_api[api]['n']+=1;by_api[api]['total']+=float(r['ns'])
        if api=='match_ids_into' and masks[name]:
            key='mask'
        elif c['candidates']<c['docs']/4:
            key='sparse'
        elif c['fan']:
            key='sharing'
        else:key='other'
        controls[api,key]['n']+=1;controls[api,key]['total']+=float(r['ns'])
    print('api proxy n baseline_cost_share')
    for k,c in sorted(controls.items()):
        api,key=k
        assert by_api[api]['n']==387
        print(api,key,c['n'],f"{c['total']/by_api[api]['total']:.2%}")
if __name__=='__main__': summary()
