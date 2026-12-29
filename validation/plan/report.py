"""Validate timing, CPU, units, and proof, then report unweighted and weighted ratios."""
import csv
import math
import sys
from collections import defaultdict
from statistics import median
from pathlib import Path

root = Path(__file__).resolve().parent
sys.path[:0] = [str(p / 'scripts' / 'perf') for p in [root/'tree', *root.parents]]
import native_report as n


def one(panel, variant, baseline):
    layout = {}
    def read(v):
        return n.read(root/'runs'/f'{panel}-{v}.tsv', plan=layout)
    noise = n.drift(read(baseline))
    observed = read(variant)
    plan = (root/'plans'/f'{panel}.txt').read_text().splitlines()
    assert plan == list(observed), panel
    costs = defaultdict(lambda: defaultdict(lambda: defaultdict(float)))
    units = {}
    with (root/'runs'/f'{panel}-{variant}.tsv').open() as f:
        for row in csv.DictReader(f, delimiter='\t'):
            if row['side'] == '0':
                units[row['cell']] = int(row['units_per_pass'])
                costs[row['cell']][row['pair']][row['block']] += int(row['cpu_ns']) / (2*int(row['passes'])*units[row['cell']])
    for cell, pairs in observed.items():
        weight = median(median(b.values()) for b in costs[cell].values())
        yield cell, pairs, noise, weight, units[cell]


def summary(title, by_panel):
    grouped = defaultdict(list)
    for cell, *other in by_panel:
        suite, name, api = cell.split('/')
        keys = ['all', api]
        if suite == 'external':
            lang, length, family = name.split('-',2)
            keys.extend([length, family, lang])
        else:
            keys.append(suite)
        for key in keys:
            grouped[key].append((cell, *other))
    print(f'\n{title:39}   cells       cpu     wall lower higher  weighted   replay')
    for key in sorted(grouped, key=lambda k:(k!='all',k)):
        sample = grouped[key]
        fit = defaultdict(list)
        low = high = 0
        total, delta, replay, diff = 0, 0, 0, 0
        for cell, pairs, noise, weight, units in sample:
            cpu, wall = map(median, zip(*pairs))
            assert all(map(math.isfinite, [cpu, wall]))
            fixture=cell.rsplit('/',1)[0]
            fit[fixture].append((cpu,wall,weight,weight*units))
            sign = n.direction(pairs, noise)
            low += sign < 0
            high += sign > 0
        means = [tuple(sum(a)/len(a) for a in zip(*v)) for v in fit.values()]
        for observations in fit.values():
            for cpu, _, w, times in observations:
                total += w / len(observations)
                delta += w * math.expm1(cpu) / len(observations)
                replay += times / len(observations)
                diff += times * math.expm1(cpu) / len(observations)
        cpu, wall = [math.expm1(sum(m)/len(m)) for m in list(zip(*means))[:2]]
        print(f'{key:39} {len(sample):6}  {cpu:+8.2%} {wall:+8.2%} {low:5} {high:6} {delta/total:+8.2%} {diff/replay:+8.2%}')
    for cell,pairs,noise,*_ in grouped['all']:
        if n.direction(pairs,noise)>0:
            print('higher',cell,*(f'{math.expm1(median(t)):+.2%}' for t in zip(*pairs)))


def full():
    groups=defaultdict(list)
    seen=set()
    for line in (root/'results'/'labels').read_text().splitlines():
        cpu,panel,variant,_,_,ms,blocks,pairs=line.split()
        assert (panel,variant) not in seen
        seen.add((panel,variant))
        if variant in ('aa','vs-aliased-aa'): continue
        baseline='vs-aliased-aa' if variant.startswith('vs-') else 'aa'
        if not (root/'runs'/f'{panel}-{variant}.tsv').exists(): continue
        group=panel if panel.endswith('-repeat') else ('raw' if panel.startswith('solo') else 'mixed' if panel.startswith('rules-') else 'bank' if panel.startswith(('fresh-','confirm-','hold-')) else panel)
        rows=list(one(panel,variant,baseline))
        groups[variant,group].extend(rows)
        summary(f'{variant}  {panel}', rows)
    for (name,group),rows in sorted(groups.items()):
        if group in ('raw','mixed','bank'): summary(f'{name}  pooled {group}', rows)


if __name__=='__main__':
    full()
