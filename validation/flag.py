"""Freeze final repeat cells before examining repeat samples."""
from pathlib import Path
from random import Random
from statistics import median
import math
import sys

import native_report as native

root=Path(__file__).resolve().parent
panel=sys.argv[1]
reruns=[]
for key in ([panel,panel+'-more'] if panel in ('fresh','confirm') else [panel]):
    plan={}
    aa=native.read(root/'runs'/f'{key}-aa.tsv',plan=plan)
    data=native.read(root/'runs'/f'{key}-selected.tsv',plan=plan)
    noise=native.drift(aa)
    for k,pairs in data.items():
        change=math.expm1(median(p[0] for p in pairs))
        if change>=.12 or (change>=.08 and native.direction(pairs,noise)>0):
            reruns.append(k)
Random(731137).shuffle(reruns)
print(panel,len(reruns),sum('/batch_' not in k for k in reruns),'single')
(root/'plans'/f'{panel}-recheck.txt').write_text(''.join(k+'\n' for k in reruns))
