"""Longer independent A/A + A/B checks, selected by the earlier screens."""
from summary import root,read,n
from statistics import median
import math
print('panel cells cpu90 wall90 lower higher')
for plan in sorted((root/'plans').glob('*-second-pass.txt')):
    if not plan.stat().st_size:continue
    label=plan.stem
    cells,base,noise=read(label,'admit')
    up=[];lo=0
    for key,ratios in cells.items():
        direction=n.direction(ratios,noise)
        lo+=direction<0
        if direction>0:
            cpu,wall=[math.expm1(median(items)) for items in zip(*ratios)]
            size,ns=base[key]
            up.append((key,cpu,wall,ns[0]/size))
    print(label,len(cells),*(f'{math.expm1(x):.1%}' for x in noise),lo,len(up))
    for key,c,w,ns in sorted(up):
        print(f'  {key}  {c:+.2%} CPU  {w:+.2%} wall  {ns:.1f} baseline ns/unit  {ns*c:+.1f} delta ns/unit')
