import sys,math,statistics as st
from pathlib import Path
import native_report as n
r=Path(__file__).resolve().parents[1]/'runs'
def show(run,control):
    samples=n.read(r/(run+'.tsv'))
    noise=n.drift(n.read(r/(control+'.tsv')))
    def report(k,c):
        num,sz,x,y,lo,hi=n.summarize(c,noise)
        print(k,sz, f'{x:+.2%}',f'{y:+.2%}',lo,hi)
    print(run)
    report('all',samples)
    for i in [1,2,3]:
        for v in sorted(set(x.split('/')[1].split('-')[i] for x in samples)):
            report(v,{x:y for x,y in samples.items() if x.split('/')[1].split('-')[i]==v})
for run in sys.argv[1:]:
    show('diverse-'+run+'-ab','diverse-'+('all' if run.endswith('all') else 'find')+'-aa')
