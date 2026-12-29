"""Summarize recorded direct pairs. Run python3 -B report.py in this directory."""
from pathlib import Path
from statistics import median
import math
import native_report as n

def fmt(x):
    return f'{x:+.2%}'

def panel(name,control,sample,details=False):
    layout={};baseline={}
    aa=n.read(Path('runs')/f'{name}-{control}.tsv',plan=layout)
    data=n.read(Path('runs')/f'{name}-{sample}.tsv',plan=layout,baselines=baseline)
    noise=n.drift(aa)
    def summarize(label,rows):
        if rows:
            f,c,cpu,wall,lo,hi=n.summarize(rows,noise)
            unit=n.cost_mix(rows,baseline,replay=False)[0]
            replay=n.cost_mix(rows,baseline,replay=True)[0]
            print(f'{label:27} {f:3} {c:4} {fmt(cpu):>8} {fmt(wall):>8} {fmt(unit):>8} {fmt(replay):>8} {lo:3} {hi:3}')
    summarize(name,data)
    if details:
        for size in ('short','medium','long'):
            summarize(f'  length {size}',{k:v for k,v in data.items() if '-'+size+'-' in k})
        for api in sorted({k.rsplit('/',1)[1] for k in data}):
            summarize('  '+api,{k:v for k,v in data.items() if k.endswith('/'+api)})
        for k,v in sorted(data.items()):
            if n.direction(v,noise)>0:print('  slower',k,fmt(math.expm1(median(p[0] for p in v))))

print('Panel                       fix APIs      CPU     wall     unit   replay low high')
for panel_name in ['payshort','payload','paylong','paybatch','plain']:
    panel(panel_name,'aa','clean',True)
