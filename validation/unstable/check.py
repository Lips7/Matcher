"""Recompute paired CPU/wall ratios from the archived raw samples."""
from collections import defaultdict
import math
from pathlib import Path
from statistics import mean, median
import sys

root = Path(__file__).resolve().parent
sys.path.insert(0, str(root.parent / "scripts/perf"))
import native_report as n


def load(group, sample, aa='aa'):
    if sample in ('offset','key-ids','char-tail') and aa == 'aa':
        if group in {'scripts','rules-ordinary','batch','matrix-direct'}:
            aa='offset-aa'
        if group=='unseen':
            aa='start-aa'
    layout = {}
    control, cells = (n.read(root / 'runs' / f'{group}-{name}.tsv', plan=layout)
                      for name in (aa, sample))
    return cells, n.drift(control)


def changes(pairs):
    return tuple(map(median, zip(*pairs)))


def emit(name, rows):
    if not rows:
        return
    fixtures = defaultdict(list)
    low = high = 0
    for cell, pairs, drift in rows:
        fixtures[cell.rsplit('/',1)[0]].append(changes(pairs))
        direction = n.direction(pairs, drift)
        low += direction < 0
        high += direction > 0
    values = [tuple(map(mean,zip(*v))) for v in fixtures.values()]
    cpu,wall = (math.expm1(mean(t)) for t in zip(*values))
    print(f'{name:31} {len(fixtures):4} {len(rows):4} {cpu:+8.2%} {wall:+8.2%} {low:4} {high:4}')


def report(title, datasets, details=False, regressions=False):
    by = defaultdict(list)
    for group, sample, aa in datasets:
        cells, drift = load(group, sample, aa)
        for cell, pairs in cells.items():
            suite, case, api = cell.partition('@')[0].split('/')
            mode = 'batch' if api.startswith('batch_') else 'build' if api=='build' else 'single'
            row = (cell,pairs,drift)
            by[mode].append(row)
            if details:
                by[mode + ' ' + api].append(row)
                if suite == 'external':
                    lang, size, family = case.split('-',2)
                    by[f'{mode} family {family}'].append(row)
                    by[f'{mode} length {size}'].append(row)
                else:
                    by[mode + ' suite ' + suite].append(row)
            if regressions and n.direction(pairs, drift)>0:
                c,w = map(math.expm1,changes(pairs))
                print(f'up {group} {c:+.2%} {w:+.2%} {cell}')
    print(f'\n{title:31}  fix APIs      CPU     wall  low high')
    for name, rows in sorted(by.items(),reverse=False):
        emit(name,rows)


if __name__ == '__main__':
    sample = sys.argv[1]
    panels = sys.argv[2:]
    if not panels:
        panels = ['singles,batch','fresh,fresh-more,confirm,confirm-more','matrix-direct','scripts']
    for panel in panels:
        groups = panel.split(',')
        report(panel,[(g, sample,'lean-aa' if sample != 'trial' else 'aa') for g in groups],details=True,regressions=True)
