"""Recover the per-API changes discussed in the notes."""
import math
from statistics import median
import check
print('panel query guardedCPU guardedWall cappedCPU cappedWall')
for name,keys in [('repeat',['fan-constant-many128','fan-repeat-count3']),('small',['bit-prefix-n4b346','bit-prefix-n4b32','pay-early-n4','pay-early-n8']),('real',['de-short-modest','es-short-modest','de-short-spread'])]:
    variants=[check.load(name,v)[0] for v in ('guarded','capped')]
    for cell in sorted(variants[0]):
        if cell.split('/')[1] in keys:
            print(name,cell,*[f'{math.expm1(x):+.2%}' for v in variants for x in check.changes(v[cell])])
