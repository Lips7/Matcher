"""Subtract two fixed pass counts with identical construction and validation."""
from pathlib import Path
import csv,sys,math,statistics as st
from collections import defaultdict
root=Path(__file__).resolve().parent
partial='--partial' in sys.argv
def read(folder,worker,reps):
    prefix=folder/(worker+'-'+str(reps))
    events,totals=prefix.with_suffix('.data').read_text().splitlines()
    assert events.startswith('events: ') and totals.startswith('totals: ')
    return dict(zip(events.split()[1:],map(int,totals.split()[1:]),strict=True)),prefix.with_suffix('.out').read_text().splitlines()[-1]
def run():
    if not partial:assert (root/'all.done').exists()
    for group,name,api,rows in csv.reader((root/'cases.tsv').open(),delimiter='\t'):
        folder=root/f'{group}-{name}-{api}'
        proof=None
        for v in ['solid16']+(['literal25','ordinal25'] if name.endswith('mixed') else ['ready25']):
            if partial and not (folder/(v+'-20.data')).exists():continue
            a,x=read(folder,v,5);b,y=read(folder,v,20)
            if proof is None:proof=x
            assert x==y==proof and x.split()[0]==rows and a.keys()==b.keys()
            counts={k:(b[k]-a[k])/(15*int(rows)) for k in b}
            assert min(counts[k] for k in ('Ir','Dr','Dw','Bc'))>0
            if v=='solid16':reference=counts;continue
            yield v,name,api,reference,counts
columns=('Ir','Dr','Dw','Bc','Bcm','Bi','Bim','D1mr','D1mw','I1mr')
groups=defaultdict(list)
if '--cells' in sys.argv:print('variant fixture api worker',*columns)
for v,name,api,a,b in run():
    for key in ('all',api,name.split('-')[1]):
        groups[v,key].append((a,b))
    if '--cells' in sys.argv:
        for tag,d in [('reference',a),('candidate',b)]:print(v,name,api,tag,*(f'{d[k]:.4f}' for k in columns))
if '--cells' not in sys.argv:
    print('worker scope cells gIr_pct',*(x+'_delta_per_doc' for x in columns))
    for (v,key),g in sorted(groups.items()):
        print(v,key,len(g),f"{st.geometric_mean(b['Ir']/a['Ir'] for a,b in g)-1:+.2%}",*(f'{st.fmean(b[k]-a[k] for a,b in g):+.3f}' for k in columns))
