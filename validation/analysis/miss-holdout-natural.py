"""Join off-clock guard6 route counters to existing paired single and batch reports."""
from argparse import ArgumentParser
from collections import Counter, defaultdict
from csv import DictReader
from math import expm1
from pathlib import Path
from statistics import mean, median
import sys
root = Path(__file__).resolve().parent
p = ArgumentParser(description=__doc__)
p.add_argument('--repo', type=Path, default=Path('/workspace/Matcher'))
p.add_argument('--runs', type=Path, default=root/'final/runs')
p.add_argument('--trace', type=Path, default=root/'miss-holdout-cjk.txt')
p.add_argument('--variant', default='guard6')
p.add_argument('--panel', default='natural-cjk')
p.add_argument('--single-only', action='store_true')
a = p.parse_args()
sys.path.insert(0,str(a.repo/'scripts/perf'))
import native_report as report
probes = {}
with a.trace.open() as src:
    for row in DictReader(src,delimiter=' '):
        name,api = row.pop('case'),row.pop('api')
        probes[name,api] = Counter({k:int(v) for k,v in row.items()})
def bucket(k):
    _,name,api = k.split('/')
    lang,band,rank = name.split('-')
    plain = api.removeprefix('batch_')
    plain += '_into' if plain in ('match_ids','find_all') else ''
    r = probes[name,plain]
    mode = ('both' if r['alias'] and r['calls'] else 'alias' if r['alias'] else 'dense' if r['calls'] else
            'sparse-alias' if r['sparse_alias'] else 'sparse' if r['sparse']
            else 'prefix' if r['prefix'] else 'other')
    return lang,band,rank,mode,r
for panel in ([a.panel] if a.single_only else [a.panel,a.panel+'-batch']):
    plan,base = {},{}
    control = report.read(a.runs/f'{panel}-aa.tsv',plan=plan)
    sample = report.read(a.runs/f'{panel}-{a.variant}.tsv',plan=plan,baselines=base)
    noise=report.drift(control)
    groups=defaultdict(dict)
    for k,v in sample.items():
        lang,band,rank,mode,r = bucket(k)
        for key in ['all','mode='+mode,lang,lang+'-'+('tail' if rank.startswith('tail') else 'head'),lang+'-'+rank]:
            groups[key][k]=v
    print(panel, 'routes measured directly for singles, inferred only for batch')
    print('set cells cpu wall unit_cpu lower higher prefix_calls sparse sparse_alias dense_steps zero alias_steps alias_zero')
    for label in sorted(groups):
        sub=groups[label]
        f,n,c,w,down,up=report.summarize(sub,noise)
        mode=report.cost_mix(sub,base,replay=False)[0]
        total=sum((bucket(k)[-1] for k in sub),Counter())
        print(f'{label:18} {n:4} {c:+7.2%} {w:+7.2%} {mode:+7.2%} {down:3} {up:3}',
              *(total[k] for k in ['prefix','sparse','sparse_alias','steps','zero','alias_steps','alias_zero']))
    print('Flagged increases')
    for k in sorted(sample):
        if report.direction(sample[k], noise) != 1:
            continue
        lang,band,rank,mode,r = bucket(k)
        print(k,mode,*(f'{expm1(x):+.2%}' for x,y in sample[k]),
              f'{base[k][1][0]/base[k][0]:.1f} ns/document')
