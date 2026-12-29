"""Compare views11 and source12 Callgrind per-pass deltas and proof outputs."""
from pathlib import Path
import re

root = Path(__file__).resolve().parent
cases = [tuple(line.split('\t', 1)) for line in (root / 'cases.tsv').read_text().splitlines() if line]
events = ('Ir', 'Dr', 'Dw', 'I1mr', 'D1mr', 'D1mw', 'ILmr', 'DLmr', 'DLmw', 'Bc', 'Bcm', 'Bi', 'Bim')
proofs = {}

def totals(stem):
    line = next(line for line in (root / (stem + '.data')).read_text().splitlines() if line.startswith('summary:'))
    return tuple(map(int, line.split()[1:]))

def proof(stem):
    lines = (root / (stem + '.out')).read_text().splitlines()
    rows = [line for line in lines if re.fullmatch(r'\d+ [0-9a-f]{16}', line)]
    if len(rows) != 1:
        raise ValueError(f'{stem}: expected one proof output, got {rows}')
    return rows[0]

def per_pass(panel, cell, side):
    name = panel + '-' + cell.replace('/', '-')
    a, b = (name + f'-{side}-{n}' for n in (10, 30))
    proofs[(panel, cell, side, 10)] = proof(a)
    proofs[(panel, cell, side, 30)] = proof(b)
    if proofs[(panel, cell, side, 10)] != proofs[(panel, cell, side, 30)]:
        raise ValueError(f'{panel} {cell} {side}: proof changed across repetition counts')
    x, y = totals(a), totals(b)
    if len(x) != len(events) or len(y) != len(events):
        raise ValueError(f'{panel} {cell} {side}: unexpected event count')
    return tuple((v - u) / 20 for u, v in zip(x, y))

print('panel\tcell\tevent\tviews11_per_pass\tsource12_per_pass\tdelta')
for panel, cell in cases:
    base = per_pass(panel, cell, 'on-views11')
    candidate = per_pass(panel, cell, 'on-source12')
    for event, x, y in zip(events, base, candidate):
        print(f'{panel}\t{cell}\t{event}\t{x:.2f}\t{y:.2f}\t{y-x:+.2f}')
    if len({proofs[(panel, cell, side, reps)] for side in ('on-views11', 'on-source12') for reps in (10, 30)}) != 1:
        raise ValueError(f'{panel} {cell}: proof differs across workers/repetitions')
print(f'proofs_equal={len(cases)} all_cells_reps=10,30')
for key, value in sorted(proofs.items()):
    panel, cell, side, reps = key
    print(f'proof\t{panel}\t{cell}\t{side}\t{reps}\t{value}')
