"""Inspect R22 self costs. Inline envelopes include unmodified dispatch and output work."""
from collections import Counter, defaultdict
from pathlib import Path
from statistics import mean
import csv
P=Path(__file__).resolve().parents[2]/'twentysecond/paths/symbols.tsv'
cost=defaultdict(Counter)
for row in csv.DictReader(P.open(),delimiter='\t'):
    panel,name,api=row['panel'],row['cell'].split('/')[1],row['cell'].split('/')[2]
    d=cost[(panel,name,api)]
    f=row['function']
    type_=None
    if f=='TOTAL':type_='all'
    elif api=='find' and f.startswith('<matcher_rs::compiler::Compiled>::visit_proofs::<false,'):type_='pos'
    elif api=='find_all_into' and f=='<matcher_rs::compiler::Compiled>::append_find_all':type_='pos'
    elif f=='<matcher_rs::query::scratch::Ids>::notify':type_='notify'
    elif '::matching_indices' in f:type_='settle'
    elif f=='<matcher_rs::query::scratch::Ids>::mask_fact':type_='mask'
    if type_:
        for k in ['Ir','Bcm','D1mr','calls']:
            d[type_,k]+=float(row[k])
assert len(cost)==56
groups=defaultdict(list)
print('name api envelope_Ir% pos_Ir notify_Ir settle_Ir mask_Ir')
for (panel,name,api),d in sorted(cost.items()):
    groups['all',api].append(d)
    groups['mixed' if name.endswith('-mixed') else 'other',api].append(d)
    total=sum(d[k,'Ir'] for k in ('pos','settle','notify'))
    print(name,api,f"{total/d['all','Ir']:.2%}",*(f"{d[k,'Ir']:.2f}" for k in ('pos','notify','settle','mask')))
print('group api n notify_positive mask_positive Ir% Bcm% D1mr%')
for (group,api),entries in sorted(groups.items()):
    def share(d,event):
        return sum(d[k,event] for k in ('pos','settle','notify'))/d['all',event]
    print(group,api,len(entries),sum(d['notify','calls']>0 for d in entries),sum(d['mask','calls']>0 for d in entries),
          *(f"{mean(share(d,event) for d in entries):.2%}" for event in ('Ir','Bcm','D1mr')))
