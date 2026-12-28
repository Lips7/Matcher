"""Compare equal unit counts and verified proofs in the fixed-work suites."""
import csv
import statistics
import sys
from pathlib import Path


def read(filename):
    with filename.open() as f:
        records = list(csv.DictReader(f, delimiter="\t"))
    result = {(r['suite'], r['case'], r['query']): r for r in records}
    if not result or len(result) != len(records):
        raise ValueError(f"Empty or duplicate rows in {filename}")
    return result


def run(base, candidate, name):
    a, b = read(base), read(candidate)
    if a.keys() != b.keys():
        raise ValueError(f"Workload mismatch in {name}")
    for key in a:
        if any(a[key][field] != b[key][field] for field in ('units', 'proof')):
            raise ValueError(f"Work or signature changed in {key}")
        if min(int(a[key]['units']), int(a[key]['Ir']), int(b[key]['Ir'])) < 1:
            raise ValueError(f"Empty measurement in {key}")
    for group in ('build', 'serial', 'batch'):
        keys = [k for k in a if group == (
            'build' if k[2] == 'build' else 'batch' if k[2].startswith('batch_') else 'serial')]
        if not keys:
            continue
        changes = {k: 100 * (int(b[k]['Ir']) / int(a[k]['Ir']) - 1) for k in keys}
        c = changes.values()
        aggregate = 100 * (sum(int(b[k]['Ir']) for k in keys) /
                           sum(int(a[k]['Ir']) for k in keys) - 1)
        print(name, group, len(keys), f'{statistics.median(c):+.2f}',
              f'{aggregate:+.2f}', sum(x < -5 for x in c), sum(x > 5 for x in c),
              f'{min(c):+.2f}', f'{max(c):+.2f}', sep='\t')
        if '--detail' in sys.argv:
            for key in sorted(changes, key=changes.get, reverse=True):
                if changes[key] > 5:
                    print('  ', *key, f'{changes[key]:+.2f}%')


if __name__ == '__main__':
    root = Path(__file__).parent
    lines = ['corpus-dev', 'holdout', 'matrix', 'mixed-rules', 'decisions', 'batch']
    print('suite', 'group', 'n', 'median_pct', 'sum_pct', 'down_gt5',
          'up_gt5', 'min_pct', 'max_pct', sep='\t')
    for suite in lines:
        run(root / f'base-{suite}/ir.tsv', root / f'final-{suite}/ir.tsv', suite)
