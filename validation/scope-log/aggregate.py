from pathlib import Path
from statistics import median
from math import exp
import sys,csv
sys.path.insert(0,'scripts/perf')
import native_report as nr
D=Path(__file__).parent
name=sys.argv[1] if len(sys.argv)>1 else 's1'
def agg(label,cells):
    n,total,c,w,_,_=nr.summarize(cells,(0,0))
    print(f'{label} {n} fixtures {total} cells cpu {c:+.2%} wall {w:+.2%}')
def abs_time(k):
    n=D/(name+'-'+k+'.tsv')
    samples={}
    for r in csv.DictReader(n.open(),delimiter='\t'):
        cell=r['cell']; units=int(r['units_per_pass'])*int(r['passes'])
        side=int(r['side'])
        records=samples.setdefault(cell,[[[],[]],[[],[]]])
        for col,key in enumerate(('cpu_ns','wall_ns')):
            records[col][side].append(int(r[key])/units)
    return {cell:[median(s) for col in vals for s in col] for cell,vals in samples.items()}
def block(label,files):
    data={};absolute={}; higher=[];lower=[]
    for k in files:
        plan={}
        control=nr.read(D/('aa-'+k+'.tsv'),plan=plan)
        subset=nr.read(D/(name+'-'+k+'.tsv'),plan=plan)
        drift=nr.drift(control)
        data.update(subset); absolute.update(abs_time(k))
        for c,pairs in subset.items():
            d=nr.direction(pairs,drift)
            if d>0:higher.append(c)
            if d<0:lower.append(c)
    agg(label,data)
    print('direction',len(lower),'lower',len(higher),'higher',len(data)-len(higher)-len(lower),'other')
    if label!='stress':
        for selector in ['-topics/', '-exceptions/', '-choices/', '-localized/', '-short-','-medium-','-long-','-mixed-small/','-mixed/','/de-','/en-','/es-','/fr-','/it-','/nl-']+sorted(set('/'+c.split('/')[-1] for c in data)):
            cells={cell:rows for cell,rows in data.items() if (cell.endswith(selector) if selector.startswith('/') and not selector.endswith('-') else selector in cell)}
            if cells:agg(selector,cells)
    records={c:[exp(median(group))-1 for group in zip(*pairs)] for c,pairs in data.items()}
    with (D/f'{name}-{label}-summary.tsv').open('w') as f:
        print('cell','baseline_cpu_ns','candidate_cpu_ns','baseline_wall_ns','candidate_wall_ns','cpu_delta','wall_delta','direction',sep='\t',file=f)
        for c,v in sorted(records.items(),key=lambda item:-item[1][0]):
            print(c,*[f'{n:.2f}' for n in absolute[c]], *[f'{n:+.2%}' for n in v], 'lower' if c in lower else 'higher' if c in higher else 'other', sep='\t',file=f)
for label,suffix in [('single',''),('batch','batch'),('build','build')]:
    if (D/(name+'-ud2'+suffix+'.report')).exists():block(label,['ud1'+suffix,'ud2'+suffix])
for label,k in [('stress','hazard'),('peak','hazard-peak'),('std','std'),('ordinary','ordinary')]:
    if (D/(name+'-'+k+'.report')).exists(): block(label,[k])
