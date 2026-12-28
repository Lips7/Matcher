"""Rerun material measured regressions with independent controls."""
from pathlib import Path
from random import Random
from statistics import median
import sys,math
import native_report as n
root=Path(__file__).resolve().parent
panel=sys.argv[1]
schedule={}
m=root/'runs'
noise=n.drift(n.read(m/(panel+'-aa.tsv'),plan=schedule))
rows=n.read(m/(panel+'-ab.tsv'),plan=schedule)
cells=[]
for k,pairs in rows.items():
    cost=math.expm1(median(s[0] for s in pairs))
    if cost>=.12 or (cost>=.08 and n.direction(pairs,noise)>0) or (panel=='fresh' and '-norm/' in k):
        cells.append(k)
Random(915261).shuffle(cells)
print(panel,len(cells),'of',len(rows))
if cells:
    (root/'plans'/(panel+'-repeat.txt')).write_text(''.join(k+'\n' for k in cells))
