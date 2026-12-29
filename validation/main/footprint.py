from diagnosis import root, rows
import csv
from statistics import mean,median
from collections import defaultdict
def read(group):
    def one(name):
        with (root/f'results/{group}-memory-{name}.tsv').open() as f:
            return {r['fixture']:(int(r['net_bytes']),int(r['peak_extra_bytes'])) for r in csv.DictReader(f,delimiter='\t')}
    x,y,z=(one(k) for k in ('ref','merge','admit'))
    assert x.keys()==y.keys()==z.keys()
    print('panel',group,'full dictionaries',len(x))
    print('metric (bytes) | mean/median/max across dictionaries')
    for name,idx,v in [('base',0,x),('scalar',0,y),('admit',0,z),('base peak',1,x),('scalar peak',1,y),('admit peak',1,z)]:
        a=[t[idx] for t in v.values()]
        print(f'{name:13} {mean(a):9.0f} {median(a):9.0f} {max(a):9d}')
    diffs=[z[k][0]-y[k][0] for k in z if z[k][0]-y[k][0]>8]
    print('positive auxiliary heap deltas',len(diffs),f'{mean(diffs):.0f} mean {median(diffs):.0f} median {max(diffs)} max' if diffs else 'none')
def report(group,v):
    suffix='-dual' if v=='twinline' else ''
    labels=['unseen'] if group=='unseen' else ['vocab-pilot','vocab-further']
    build=[t[:2] for _,t in rows(group+'-build'+suffix,v)]
    print(group, v,'build old/new/delta ns')
    a,b=map(mean,zip(*build))
    print(f'{a:.0f} {b:.0f} {b-a:+.0f}')
    stats=defaultdict(list)
    for panel in labels:
        for key,sample in rows(panel+suffix,v):
            tag=key.split('/')[1].split('-')[1]
            stats[tag].append(sample[:2])
            stats['all'].append(sample[:2])
    print('Mean over query cells in ns and documents to amortize build delta')
    for key in sorted(stats):
        x,y=map(mean,zip(*stats[key]))
        n=max(0,b-a)/(x-y) if x>y else float('inf')
        print(f'{key:8} {x:9.1f} {y:9.1f} {n:9.1f}')
if __name__=='__main__':
    import sys
    for g in ['vocab','unseen']:
        read(g)
        for v in sys.argv[1:]:report(g,v)
