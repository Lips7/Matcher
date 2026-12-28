"""Cross-check symbol changes across the same Callgrind workloads."""
import csv
from pathlib import Path
from collections import defaultdict
from math import log,expm1
from statistics import mean
root=Path(__file__).resolve().parents[1]/'explain'
def load(name):
    records={}
    with open(root/(name+'.tsv')) as f:
        for row in csv.DictReader(f,delimiter='\t'):
            key=(row['suite'],row['case'],row['query'])
            assert key not in records
            records[key]=row
    return records
variants=('base','key-ids','char-tail')
ref,mid,end=map(load,variants)
assert ref.keys()==mid.keys()==end.keys()
symbol='compiler.Group> as core'
g=defaultdict(list)
for key,a in sorted(mid.items()):
    suite,case,api=key
    if api=='build':continue
    assert ref[key]['units']==a['units']==end[key]['units']
    mode='batch' if api.startswith('batch_') else 'single'
    hit=int(a.get(symbol,0))>0
    g[mode+(' with iterator' if hit else ' other')].append(key)
    if suite.startswith('corpus-'):g[mode+' corpus'].append(key)
    if case in ('zh-short-normalize','han-compound-32','shift-pair','split-early-32','normalize-ascii-short-32'):
        g[case+' '+api].append(key)
print('Callgrind Ir, geometric means by API cell. Baseline selection for the iterator subset uses 1f3b42c only.')
print('label  cells   1f3b42c/base   843829b/base   843829b/1f3b42c  iterator symbol counts at all three stages')
for label,keys in sorted(g.items()):
    def delta(x,y):return f'{expm1(mean(log(int(x[k]["Ir"])/int(y[k]["Ir"])) for k in keys)):+.2%}'
    print(f'{label:42}',len(keys),delta(mid,ref),delta(end,ref),delta(end,mid),*(sum(int(d[k].get(symbol,0)) for k in keys) for d in (ref,mid,end)))
