"""Summaries of the length interpolation, separate from actual clause panels."""
from summary import read,root,report
from check import changes
from statistics import mean
from math import expm1
from collections import defaultdict

for v in sorted({row.split()[2] for row in (root/'results/labels').read_text().splitlines() if row.split()[1]=='ranges' and row.split()[2]!='aa'}):
    if not (root/'results'/f'ranges-{v}.txt').exists():continue
    data,b,d=read('ranges',v)
    print(v,'per-fixture paired gCPU, main group cost per query and replay totals')
    table=defaultdict(lambda:defaultdict(list))
    report('ranges','ranges',v)
    for k,pairs in data.items():
        lang,size,family=k.split('/')[1].split('-')
        g=family.rstrip('0123456789')
        table[int(size)][g].append(changes(pairs)[0])
    groups=['head','tail','case','topics','choices']
    print('bytes','   '.join(groups))
    for z,vals in sorted(table.items()):
        print('%5d'%z,*[f'{expm1(mean(vals[g])):+8.1%}' for g in groups])
    for g in groups:report(g,'ranges',v,select=lambda k:'-'+g in k)
