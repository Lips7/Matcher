import math,sys
import native_report as n
from pathlib import Path
import collections, statistics
root=Path(__file__).resolve().parent
group,sample=sys.argv[1:]
layout={}
bases={}
control=n.read(root/'runs'/f'{group}-aa.tsv',plan=layout)
ab=n.read(root/'runs'/f'{group}-{sample}.tsv',plan=layout,baselines=bases)
noise=n.drift(control)
print(group,sample,'A/A p90 log',noise)
print('Group             cases cells   gCPU    gWall low high   unitCPU   unitWall')
by=collections.defaultdict(dict)
for cell,pairs in ab.items():
    suite,case,api=cell.split('/')
    fields=case.split('-')
    for k in ['All',fields[0],fields[1],fields[-1],api]:
        by[k][cell]=pairs
for k,cells in by.items():
    count,ncell,cpu,wall,low,high=n.summarize(cells,noise)
    u,w,*_=n.cost_mix(cells,bases,replay=False)
    print(f'{k:20} {count:3} {ncell:3} {cpu:+7.2%} {wall:+7.2%} {low:3} {high:3} {u:+8.2%} {w:+8.2%}')
for cell,pairs in sorted(ab.items()):
    c,w=map(math.expm1,map(statistics.median,zip(*pairs)))
    units,times=bases[cell]
    print(f'{n.direction(pairs,noise):2} {c:+7.2%} {w:+7.2%} {times[0]/units:8.1f}ns {cell}')
