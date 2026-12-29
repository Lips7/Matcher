import csv,sys,math
from pathlib import Path
from collections import defaultdict
from statistics import mean,median
from check import load,changes
root=Path(__file__).resolve().parent
def costs(g, sample):
    rows=defaultdict(lambda:[[],[]]);units={}
    with (root/'runs'/f'{g}-{sample}.tsv').open() as f:
        for r in csv.DictReader(f,delimiter='\t'):
            k=r['cell']
            units[k]=int(r['units_per_pass'])
            rows[k][int(r['side'])].append(int(r['cpu_ns'])/int(r['passes'])/units[k])
    return {k:(median(a),median(b),units[k]) for k,(a,b) in rows.items()}
def rows(g,variant):
    cells,d=load(g,variant)
    for key,(a,b,n) in costs(g,variant).items():
        c,w=changes(cells[key])
        yield key,(a,b,n,c,w)
def report(v,groups):
    by=defaultdict(list)
    for g in groups:
        for key,x in rows(g,v):
            fixture=key.split('/')[1]
            lang=fixture.split('-')[0]
            by[lang].append(x);by['total'].append(x)
    print(v,groups)
    print('lang n     ns old->new            CPU   wall equal-time replay')
    for k,r in sorted(by.items()):
        print(f'{k:<6}{len(r):3} {mean(x[0] for x in r):9.1f} {mean(x[1] for x in r):9.1f}   ',end='')
        print(' '.join(f'{math.expm1(mean(x[i] for x in r)):+7.2%}' for i in [3,4]), end=' ')
        print(' '.join(f'{sum(a*math.expm1(c)*n**i for a,b,n,c,w in r)/sum(a*n**i for a,b,n,c,w in r):+7.2%}' for i in [0,1]))
def payback(v,groups):
    build={key.split('/')[1].replace('-short',''):x[1]-x[0] for key,x in rows('vocab-build',v)}
    d=defaultdict(lambda:defaultdict(list))
    for g in groups:
        for key,(a,b,*_) in rows(g,v):
            lang,band,kind=key.split('/')[1].split('-')
            for k in (lang+'-'+kind,lang,'all'):
                for bl in (band,'all'):d[k][bl].append(a-b)
    print(v,groups)
    print('dictionary build delta (ns) and break-even documents [short, medium, long, mean], equally weighted across APIs. dash for no query win')
    for k,q in sorted(d.items()):
        cost=mean(x for label,x in build.items() if k=='all' or label==k or label.split('-')[0]==k)
        print(f'{k:13s}{cost:10.0f}   ',end='')
        for b in ['short','medium','long','all']:
            saved=mean(q[b])
            print(f'{math.ceil(max(cost,0)/saved):7}' if saved>0 else '      -',end=' ')
        print()
if __name__=='__main__':
    for panels in sys.argv[2:]:
        if panels.startswith('~'):payback(sys.argv[1],panels[1:].split(','))
        else:report(sys.argv[1],panels.split(','))
