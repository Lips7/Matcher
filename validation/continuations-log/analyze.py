import sys, math, statistics as st
from pathlib import Path
from collections import defaultdict
from native_report import read, drift, direction, summarize
root=Path(__file__).parent
name=sys.argv[1]
for label in sys.argv[2:]:
    plan={}
    aa=read(root/f'{label}-aa.tsv',plan=plan)
    raw=read(root/f'{label}-{name}.tsv',plan=plan)
    noise=drift(aa)
    groups=defaultdict(dict)
    for key,val in raw.items():
        suite,case,api=key.split('/')
        for group in (f'{label}:overall',f'api:{api}',f'suite:{suite}'):
            groups[group][key]=val
        if label in ('proof','family','scripts','bursts','decoys'):
            groups['shape:'+case.rsplit('-',1)[-1]][key]=val
            groups['kind:'+case.rsplit('-',1)[0]][key]=val
        if label == 'mask': groups[case][key]=val
        if label == 'guards': groups[case.split('-')[0]][key]=val
        if label == 'wordchecks': groups[case.split('-')[0]][key]=val
    print(label, name, 'A/A p90', *('%+.2f'%(100*math.expm1(x)) for x in noise))
    print('group\tfixtures\tcells\tCPU\twall\tlower\thigher')
    for g,data in groups.items():
        n,m,c,w,lo,hi=summarize(data,noise)
        print(g,n,m,f'{c:+.2%}',f'{w:+.2%}',lo,hi,sep='\t')
    for k,v in raw.items():
        d=direction(v,noise)
        avg=st.median(x[0] for x in v)
        if d > 0 or avg>math.log(1.12):
            print('flag',k,d,*(f'{math.expm1(x):+.2%}' for x in map(st.median,zip(*v))), sep='\t')
