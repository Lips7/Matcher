from pathlib import Path
from random import Random
from statistics import median
import math
import sys
import native_report as native

root = Path(__file__).resolve().parent
panel = sys.argv[1]
plan = {}
control = native.read(root/'runs'/f'{panel}-aa.tsv', plan=plan)
data = native.read(root/'runs'/f'{panel}-ab.tsv', plan=plan)
noise = native.drift(control)
cells = []
for k, pairs in data.items():
    change = math.expm1(median(p[0] for p in pairs))
    if change>=.12 or native.direction(pairs,noise)>0:
        cells.append(k)
        print(k, f"{change:+.2%}")
Random(731137).shuffle(cells)
print(panel, len(cells))
(root/'plans'/f'{panel}-recheck.txt').write_text(''.join(k+'\n' for k in cells))
