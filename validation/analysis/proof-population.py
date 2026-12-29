"""Syntactic census of range fixtures. Equal literals are approximated on NORMALIZE via casefold."""
import re
from pathlib import Path
from collections import Counter
root=Path(__file__).resolve().parent
print("panel cases docs rules unary pair ctd alt veto positive_shared_% unique_rules_% all_unique single_spelling with_count shared_nocc")
for panel, sub in [('blend','fourth/blend'), ('large','fourth/large'),('scale','third/scale'), ('blind','fourth/blind2')]:
  src=root.parent/sub/'data/external'
  where={'blend':'blend-find','large':'large-find','scale':'scale-find','blind':'blind-first'}
  labels=dict(x.split() for x in (root/'blend/panels.tsv').read_text().splitlines())
  allstats={}
  for q in (root/'plans'/f'{where[panel]}.txt').read_text().splitlines():
    k=q.split('/')[1]
    rows=(src/(k+'.rules')).read_text().splitlines()
    docs=(src/(k+'.docs')).read_bytes().count(b'\n')
    family=labels[k] if panel=='blend' else k.split('-')[-1].rstrip('0123456789')
    stats=Counter(cases=1,rules=len(rows),docs=docs)
    counter=Counter()
    conditions=[]
    for i,r in enumerate(rows):
        if i%2==1:r=r.casefold()
        items=[]
        veto=False
        for term in re.split('([&~])',r):
            if term=='~': veto=True;continue
            if term=='&':continue
            if term.endswith('{0,1}'):
                veto=True
                term=term[:-5]+'{2,}'
            items.append(((i%2,tuple(sorted(term.split('|')))),veto))
        conditions.append(items)
        stats['unary' if len(items)==1 else 'pair' if len(items)==2 else 'wide']+=1
        stats['veto']+=veto
        stats['ctd']+='{' in r
        stats['alt']+='|' in r
        counter.update([t for t,v in items])
    stats['all_unique']=all(n==1 for n in counter.values())
    stats['single_spelling']=stats['alt']==0
    stats['with_count']=stats['ctd']!=0
    stats['shared_nocc']=stats['ctd']==0 and not stats['all_unique']
    for items in conditions:
        stats['unique']+=all(counter[t]==1 for t,v in items)
        stats['shared_positive']+=any(counter[t]>1 for t,v in items if not v)
    for tag in [panel,panel+'_'+family]:
        allstats.setdefault(tag,Counter()).update(stats)
  for key, stats in allstats.items():
    print(key, *(stats[x] for x in 'cases docs rules unary pair ctd alt veto'.split()), *(round(100*stats[x]/stats['rules'],1) for x in ['shared_positive','unique']), *(stats[x] for x in 'all_unique single_spelling with_count shared_nocc'.split()))
