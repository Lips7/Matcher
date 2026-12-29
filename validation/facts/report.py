"""Regenerate time comparisons from archived paired samples with scripts/perf on PYTHONPATH."""
from pathlib import Path
from collections import Counter
from functools import lru_cache
import native_report as n
base=Path(__file__).resolve().parent/'runs'
@lru_cache(maxsize=None)
def load(panel,version):
    schedule={}
    drift=n.drift(n.read(base/f'{panel}-aa.tsv',plan=schedule))
    costs={}
    rows=n.read(base/f'{panel}-{version}.tsv',plan=schedule,baselines=costs)
    return {k:(v,costs[k],n.direction(v,drift)) for k,v in rows.items()}
def report(name,panels,ver='barrier',selector=lambda k:True):
    names=panels.split()
    if not all((base/f'{p}-{ver}.tsv').exists() for p in names):return
    s={};c={};f=Counter()
    for p in names:
        for k,(pairs,cost,flag) in load(p,ver).items():
            if not selector(k):continue
            assert k not in s,k
            s[k]=pairs;c[k]=cost;f[flag]+=1
    if not s:return
    fixtures,count,cpu,wall,*_=n.summarize(s,(0,0))
    uc,uw,*_=n.cost_mix(s,c,replay=False)
    rc,rw,*_=n.cost_mix(s,c,replay=True)
    print(f'{name:23} {ver:8} {fixtures:3} {count:4} {cpu:+8.2%} {wall:+8.2%} {uc:+8.2%} {uw:+8.2%} {rc:+8.2%} {rw:+8.2%} {f[-1]:3} {f[1]:3}')
if __name__=='__main__':
    print('subset                  variant  fix APIs      CPU     wall     unit    uWall   replay    rWall   -   +')
    for v in ['prefix','joined','mask','aligned','barrier','scalar']:
        report('small','small',v)
        report('mixed small','small',v,lambda k:'/mixed-' in k)
        report('Han small','small',v,lambda k:'/han-' in k)
        report('Cyrillic small','small',v,lambda k:'/cyrillic-' in k)
        report('Cyrillic large','large',v,lambda k:'/cyrillic-' in k)
        report('mixed large','large',v,lambda k:'/mixed-' in k)
        report('Han large','large',v,lambda k:'/han-' in k)
        report('varied dev & holdout','small large',v)
        report('built-in mixed rules','built',v)
        report('fresh','fresh-eval',v)
        report('generated','extra',v)
        for lang in ('en','mix','ru'):
            report('generated '+lang,'extra',v,lambda k:f'/{lang}-' in k)
    for p in ['natural-check','novel-check','language-check','hold-check','extra-edges','check','extra-miss','extra-confirm']:
        report(p,p)
        report(p,p,"scalar")
    for q in ('miss','repeat','spread'):
        report('generated '+q,'extra','barrier',lambda k:f'-{q}' in k)
    for q in ('clean','late','frequent'):
        report('edits '+q,'extra-edges','barrier',lambda k:f'-{q}' in k)
    for q in ('han','mixed','outside'):
        report('edits '+q,'extra-edges','barrier',lambda k:f'/{q}-' in k)
    for size in ('32','2048'):
        for script in ('mixed','han'):
            report('repeat '+script+' '+size,'check','barrier',lambda k:f'/{script}-compound-{size}/' in k)
    for script in ('mix','ru'):
        report('repeat generated '+script,'extra-confirm','barrier',lambda k:f'/{script}-' in k)
    for q in ('miss','repeat','spread'):
        report('Russian '+q,'extra','barrier',lambda k:'/ru-' in k and f'-{q}' in k)
        report('Russian '+q,'extra','scalar',lambda k:'/ru-' in k and f'-{q}' in k)
    for size in ('32','2048'):
        for script in ('mixed','han'):
            report('repeat '+script+' '+size,'check','scalar',lambda k:f'/{script}-compound-{size}/' in k)
    for lang in ('ru','el','he','ar','ja','zh','ko','hi'):
        report('natural '+lang,'natural-check','barrier',lambda k:f'/{lang}-' in k)
        report('natural '+lang,'natural-check','scalar',lambda k:f'/{lang}-' in k)
    for script in ('bg','uk','hy'):
        for variant in ('barrier','scalar'):
            report('language '+script,'language-check',variant,lambda k:f'/{script}-' in k)
