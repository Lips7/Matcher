"""Estimate simulated instructions per whole pass by canceling startup."""
from pathlib import Path
root=Path(__file__).resolve().parent
for seed in sorted(root.glob('*-base-10.log')):
    name=seed.name.removesuffix('-base-10.log')
    observed=set()
    def count(tag,n):
        stem=root/f'{name}-{tag}-{n}'
        units,proof=stem.with_suffix('.out').read_text().splitlines()[-1].split()
        observed.add((int(units),proof))
        return next(int(r.split()[1]) for r in stem.with_suffix('.data').read_text().splitlines() if r.startswith('totals:'))
    def per_pass(tag):
        return (count(tag,30)-count(tag,10))/20
    before,after=per_pass('base'),per_pass('dispatch')
    assert len(observed)==1
    n,proof=observed.pop()
    print(f'{name} {n} rows, proof {proof}, Ir/pass {before:.2f} to {after:.2f}, {after/before-1:+.2%}, Ir/document {before/n:.2f} to {after/n:.2f}')
