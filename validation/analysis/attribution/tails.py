"""Look for consistent regressions among eligible scalar dictionaries across independently compiled workers."""
from pathlib import Path
import native_report as n
import math,statistics,sys,csv
here=Path(__file__).resolve().parent
root=Path(sys.argv[1])
workers=[]
def avg(x):return math.expm1(statistics.median(u[0] for u in x))
def read(d,p,variant):
    rows={}
    for b in ('','-batch'):
        path=root/d/'runs'/f'{p}{b}-{variant}.tsv'
        for k,v in n.read(path).items():
            if not k.startswith(('external/he-long','external/ar-long','external/hi-long')):continue
            rows[k]=avg(v)
    return rows
diag=[{k:avg(v) for lang in ('ar','he','hi') for k,v in n.read(root/'seventeenth/crossover/runs'/f'{lang}-{i}.tsv').items()} for i in (0,1,2)]
workers=[read(d,'natural-other',v) for d,v in [('thirteenth/translation','full13'),('sixteenth/fusion','solid16')]]
print('key full13 solid16 AA switch1 switch2')
for k in sorted(diag[0]):
    if '-long-' in k:print(k,*[f'{v[k]:+.1%}' for v in workers+diag])
