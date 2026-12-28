"""Estimate sensitivity to interruptions without selectively removing slow samples."""
from collections import defaultdict
from csv import DictReader
from math import log, expm1
from statistics import mean, median
import sys
endpoint=sys.argv[1] if len(sys.argv)>1 else 'char-tail'
from check import root, load, changes

def blocked(group):
    blocks=defaultdict(list)
    with (root / 'runs' / (group+'-'+endpoint+'.tsv')).open() as f:
        for r in DictReader(f,delimiter='\t'):
            blocks[r['cell'],int(r['pair']),int(r['block'])].append(r)
    kept=defaultdict(lambda:defaultdict(list))
    for (cell,pair,bid),block in blocks.items():
        assert len(block)==4
        if any(int(r['wall_ns'])>1.15*int(r['cpu_ns']) for r in block):continue
        def ratio(k):
            side=[sum(int(r[k]) for r in block if int(r['side'])==i) for i in range(2)]
            return log(side[1]/side[0])
        kept[cell][pair].append((ratio('cpu_ns'),ratio('wall_ns')))
    return kept

def fmt(rows):
    if not rows:return 'n/a'
    by_case=defaultdict(list)
    for k,v in rows:by_case[k.rsplit('/',1)[0]].append(v)
    v=[tuple(map(mean,zip(*d))) for d in by_case.values()]
    return ' '.join(f'{expm1(mean(x)):+.2%}' for x in zip(*v))

def report(name,groups):
    seen=defaultdict(list)
    for group in groups:
        cells,d=load(group,endpoint)
        sub=blocked(group)
        for cell,pairs in cells.items():
            api=cell.split('/')[-1]
            kind='build' if api=='build' else 'batch' if api.startswith('batch_') else 'single'
            v=sub[cell]
            pairs2=None
            if len(v)==len(pairs) and all(len(rows)>=2 for rows in v.values()):
                pairs2=changes([tuple(map(median,zip(*rows))) for rows in v.values()])
            seen[kind].append((cell,changes(pairs),pairs2))
    for kind,data in sorted(seen.items()):
        main=[(k,v) for k,v,_ in data]
        same=[(k,v) for k,v,f in data if f]
        pruned=[(k,f) for k,v,f in data if f]
        print(name,kind,len(pruned),len(main),fmt(main),fmt(same),fmt(pruned))

print('Exclude complete blocks when any sample has wall > 1.15 CPU. Require >=2 blocks in each pair.')
print('Selection can change the workload. Compare the same cells with and without filtering.')
print('panel mode kept total all_CPU all_wall common_CPU common_wall filtered_CPU filtered_wall')
for name,group in [('built-in',['singles','batch']),('six',['fresh','confirm','fresh-more','confirm-more']),('three',['hold-single','hold-batch','hold-build']),('four',['unseen']),('rules',['rules-ordinary']),('scripts',['scripts']),('matrix',['matrix-direct'])]:
    report(name,group)
