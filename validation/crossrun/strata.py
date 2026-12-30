"""Swap AND for OR on the same passages. Primary contrast is direct certificate vs source-first."""
from pathlib import Path
import csv
from collections import Counter
from summary import report,root
plans='cross-fr cross-es cross-de'
keys=set(k for p in plans.split() for k in (root/'plans'/(p+'.txt')).read_text().splitlines())
assert len(keys)==48
expected={r["cell"]:(r["units_per_pass"],r["proof"]) for r in csv.DictReader((root/"expected.tsv").open(),delimiter="\t")}
assert keys==expected.keys()
for trial in ['aa','views11','cert14','direct14']:
    counts=Counter()
    for f in sorted((root/'runs').glob(f'cross-*-{trial}.tsv')):
        for r in csv.DictReader(f.open(),delimiter='\t'):
            k=r['cell']
            counts[k]+=1
            v=(r['units_per_pass'],r['proof'])
            assert expected[k]==v
    assert counts.keys()==keys and set(counts.values())=={48}
    print(trial,len(counts),'matching signatures')
    if trial=='aa':continue
    for size in ['short','medium','all']:
        for rate in ['both','main','rare']:
            for op in ['Single','Compound']:
                def select(k):
                    return (rate=='both' or rate in k) and (size=='all' or size in k) and op in k
                report(f'{size[0]}-{rate}-{op}',plans,trial,select=select)
