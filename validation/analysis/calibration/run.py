"""Measure five predeclared comparisons using existing workers and A/A controls."""
import argparse
import csv
from hashlib import sha256
import io
import os
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parent
PERF = Path(os.environ.get('MATCHER_PERF', ROOT.parent / 'metrics/scripts/perf'))
sys.path.insert(0, str(PERF))
import native_layout
import native_report

SYMBOL = 'Rows>::first<true>::{closure#0}'
RESIDUES = (0, 16, 32, 48)
# The extra ordinary comparison is always separate, even if entry points align.
KINDS = ('ordinary', *(f'r{x}' for x in RESIDUES))
DATA = {
    'core': 'recover-panel/target/bench-data',
    'unseen': 'continuum/main/unseen/data',
    'shift': 'ongoing/sixth/shift/data',
    'diverse': 'continuum/ledger/mix',
}
SCHEDULE = tuple((p, p * 4 + b, '1001' if (p + b) % 2 else '0110')
                 for p in range(3) for b in range(4))


def panel(path):
    cells = {}
    labels = {}
    for name, group, key in csv.reader(path.read_text().splitlines(), delimiter='\t'):
        for api in ('find', 'is_match'):
            k = f'{key}/{api}'
            if k in labels:
                raise ValueError('duplicate ' + k)
            cells.setdefault(name, []).append(k)
            labels[k] = group
    if len(labels) != 36 or tuple(cells) != tuple(DATA):
        raise ValueError('unexpected calibration set')
    return cells, labels


def read(path, expected, plan, **kwargs):
    samples = native_report.read(path, plan=plan, **kwargs)
    schedule, signatures = plan['schedule']
    if (tuple(schedule) != SCHEDULE or {sig[0] for _, _, sig in signatures} != {'2'}
            or set(samples) != set(expected)):
        raise ValueError(f'unexpected sampling plan for {path}')
    return samples


def manifest(path, published=None):
    text = native_layout.verify(path, SYMBOL)
    if published and published.read_text() != text:
        raise ValueError(f'manifest differs from verified worker files at {path}')
    by_mod = {int(row['mod64']): row for row in csv.DictReader(io.StringIO(text), delimiter='\t')}
    if set(by_mod) != set(RESIDUES):
        raise ValueError('incomplete layout sweep')
    return text, by_mod


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--scratch', type=Path, default=Path('/workspace/scratch'))
    ap.add_argument('--layout', type=Path, default=ROOT.parents[1] / 'eighth/layout')
    ap.add_argument('--output', type=Path, default=ROOT / 'runs')
    ap.add_argument('--check-control', action='store_true')
    args = ap.parse_args()
    folder = args.layout.resolve()
    old = folder / 'proof8-runs'
    if (ROOT / 'panel.tsv').read_bytes() != (old / 'panel.tsv').read_bytes():
        raise ValueError('A/A panel differs from frozen plan')
    panels, _ = panel(ROOT / 'panel.tsv')
    a_text, a = manifest(folder / 'proof8')
    recorded = (old / 'setup.txt').read_text().splitlines()
    if not recorded[0].startswith('cpu=2 pairs=3 blocks=4 ms=4 '):
        raise ValueError('wrong control parameters')
    if {row.split()[0] for row in recorded[1:]} != {r['sha256'] for r in a.values()}:
        raise ValueError('control binaries changed')
    plans = {p: {} for p in panels}
    for p, cells in panels.items():
        read(old / f'{p}-0.tsv', cells, plans[p])
    if args.check_control:
        print(a_text, end='')
        return
    b_text, b = manifest(folder / 'offset8', folder / 'offset8/layout.tsv')
    if {r['symbol'] for r in a.values()} != {r['symbol'] for r in b.values()}:
        raise ValueError('different walker symbols')
    if 2 not in os.sched_getaffinity(0):
        raise ValueError('CPU 2 unavailable')
    for source in DATA.values():
        if not (args.scratch / source).is_dir():
            raise FileNotFoundError(source)
    out = args.output.resolve()
    out.mkdir()
    (out / 'proof8.tsv').write_text(a_text)
    (out / 'offset8.tsv').write_text(b_text)
    shutil.copy2(ROOT / 'panel.tsv', out / 'panel.tsv')
    for p in panels:
        shutil.copy2(old / f'{p}-0.tsv', out / f'{p}-aa.tsv')
    pairs = {'ordinary': ('profile-0', 'profile-0')}
    for r in RESIDUES:
        pairs[f'r{r}'] = a[r]['file'], b[r]['file']
    with (out / 'plan.tsv').open('x') as f:
        w = csv.writer(f, delimiter='\t', lineterminator='\n')
        w.writerow(['panel', 'comparison', 'proof8', 'offset8', 'cpu', 'pairs', 'blocks', 'ms', 'data'])
        for i, p in enumerate(panels):
            # Keep the fixed cells and counterbalance the position of the
            # ordinary comparison and four entry residues across panels.
            j = (2 * i) % len(KINDS)
            for key in KINDS[j:] + KINDS[:j]:
                w.writerow([p, key, *pairs[key], 2, 3, 4, 4, args.scratch / DATA[p]])
    for row in csv.DictReader((out / 'plan.tsv').read_text().splitlines(), delimiter='\t'):
        p, label = row['panel'], row['comparison']
        dest = out / f'{p}-{label}.tsv'
        cmd = [sys.executable, '-B', PERF / 'native_pair.py',
               folder / 'proof8' / row['proof8'], folder / 'offset8' / row['offset8'],
               dest, '--cpu', '2', '--pairs', '3', '--blocks', '4', '--ms', '4', *panels[p]]
        env = dict(os.environ, MATCHER_BENCH_DATA=row['data'])
        with dest.with_suffix('.log').open('x') as log:
            subprocess.run(cmd, check=True, env=env, stdout=log)
        read(dest, panels[p], plans[p])
        print(p, label, *pairs[label], len(panels[p]), 'verified', flush=True)
    # Ensure the measured files remained immutable across the schedule.
    for name, table in [('proof8', a), ('offset8', b)]:
        for row in table.values():
            if sha256((folder / name / row['file']).read_bytes()).hexdigest() != row['sha256']:
                raise ValueError('worker changed')
    (out / 'complete').write_text('All 180 comparisons verified.\n')


if __name__ == '__main__':
    main()
