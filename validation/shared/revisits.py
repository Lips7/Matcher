"""Compare all initially flagged select cells with longer paired samples."""
import math
from pathlib import Path
import check
root=Path(__file__).resolve().parent
print('panel cell original_cpu original_wall repeat_cpu repeat_wall repeat_direction')
for f in sorted((root/'runs').glob('*-focus*-select.tsv')):
    focus=f.stem.rsplit('-',1)[0]
    panel=focus.replace('-focus','').replace('raw-current','raw-short-all-current')
    before, drift=check.load(panel,'select')
    after, noise=check.load(focus,'select')
    for cell,pairs in before.items():
        if check.n.direction(pairs,drift)!=1:continue
        print(panel,cell, *[f'{math.expm1(x):+.2%}' for v in (before,after) for x in check.changes(v[cell])],check.n.direction(after[cell],noise))
