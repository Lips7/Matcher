"""Check workload correspondence and report two distinct workload weightings."""
from collections import defaultdict
import csv
import math
from pathlib import Path
from statistics import mean, median
import sys

root = Path(__file__).resolve().parent
sys.path.insert(0, str(root.parents[1] / 'scripts' / 'perf'))
from check import changes, load, n


sample = "direct" if "--direct" in sys.argv else "end"


def costs(g):
    rows = defaultdict(lambda: [[], []])
    units = {}
    with (root/'runs'/f'{g}-{sample}.tsv').open() as f:
        for r in csv.DictReader(f, delimiter='\t'):
            k = r['cell']
            units[k] = int(r['units_per_pass'])
            rows[k][int(r['side'])].append(int(r['cpu_ns']) / int(r['passes']) / units[k])
    return {k:(median(a),median(b),units[k]) for k,(a,b) in rows.items()}


def summary(title,rows):
    if not rows:
        return
    by = defaultdict(list)
    low=high=0
    for (g,k),pair,d,c in rows:
        by[g,k.rsplit('/',1)[0]].append(changes(pair))
        flag=n.direction(pair,d)
        low += flag<0
        high += flag>0
    x,y=(math.expm1(mean(v)) for v in zip(*(tuple(map(mean,zip(*a))) for a in by.values())))
    # Model one document per fixture/API or replay all docs in each fixture/API.
    z=[sum(c[1]*c[2]**e for *_,c in rows)/sum(c[0]*c[2]**e for *_,c in rows)-1 for e in (0,1)]
    print(f'{title:31s} {len(by):4d} {len(rows):4d} {x:+8.2%} {y:+8.2%} {low:4d} {high:4d} {z[0]:+8.2%} {z[1]:+8.2%}')


def collect(groups):
    allrows=[]
    for g in groups.split():
        x,d=load(g,sample)
        c=costs(g)
        assert set(x)==set((root/'plans'/f'{g}.txt').read_text().splitlines())
        print(f'control {g:26s} {math.expm1(d[0]):6.2%} {math.expm1(d[1]):6.2%}')
        allrows.extend([((g,k),v,d,c[k]) for k,v in x.items()])
    return allrows


def report(title,groups):
    rows=collect(groups)
    agg=defaultdict(list)
    higher=[]
    for row in rows:
        (g,k),v,d,c=row
        suite,case,api=k.split('/')
        mode = 'build' if api=='build' else 'batch' if api.startswith('batch_') else 'single'
        labels=['', 'api '+api]
        if suite=='external':
            lang,length,family=case.split('-',2)
            if g.startswith('real-'):
                length,family=family,length
                if lang in ('zh','ko','ja'):
                    labels.append('CJK')
            if lang.isalpha():
                labels.append('lang '+lang)
            labels += ['len '+length, 'family '+family]
            if g in ('fresh-eval','confirm-eval','hold-eval','rules-eval'):
                if api=='is_match':
                    labels.append(family+' witness')
                elif length=='long':
                    labels.append('long full')
        else:
            labels.append('suite '+suite)
        for l in labels:
            agg[mode+' '+l].append(row)
        if n.direction(v,d)>0:
            higher.append((c[1]-c[0],k,changes(v),c))
    print('\n'+title)
    print('Slice                            Fix  API      CPU     wall down   up    1-doc   replay')
    for label in sorted(agg):
        summary(label,agg[label])
    print('Repeated increases ordered by absolute CPU per unit')
    for _,k,(x,y),(b,a,_) in sorted(higher,reverse=True):
        print(f'up {k:52} {math.expm1(x):+7.2%} {math.expm1(y):+7.2%} {b:10.2f} {a:10.2f} ns')
    print()
    return len(rows)


groups={
    'Built-in controls':'core-eval core-eval-batch',
    'UD eight languages, non-ASCII literal dictionaries':'real-eval-real real-eval-real-batch real-eval-real-build',
    'ASCII documents, non-ASCII dictionaries':'real-eval-ascii real-eval-ascii-probe',
    'Mixed documents and dictionaries':'real-eval-mixed',
    'English/German ordinary literals':'real-eval-ordinary',
    'UD six languages, independent expressions':'rules-eval',
    'UD nine languages, mixed scopes':'fresh-eval confirm-eval hold-eval',
    'UD nine languages, all-veto family':'alt-eval',
    'UD three languages, rank and presence':'cross-eval'
}
if __name__=='__main__':
    total=0
    for title,group in groups.items():
        if '--partial' in sys.argv and not all((root/'runs'/f'{g}-{sample}.tsv').exists() and (root/'results'/f'{g}-{sample}.txt').exists() for g in group.split()):
            continue
        total+=report(title,group)
    print('Verified',total,'case/API cells and their matched A/A schedules')
