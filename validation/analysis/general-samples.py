"""Filter completed on-joint9 to on-ends10 samples without calling the benchmark worker."""
import argparse,math,sys,statistics
from collections import Counter
from pathlib import Path
root=Path(__file__).resolve().parent
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--runs',type=Path,default=root/'ends'/'runs')
p.add_argument('--repo',type=Path,default=root/'packed')
a=p.parse_args()
sys.path.insert(0,str(a.repo/'scripts/perf'))
import native_report as n
def read(panel):
    ref={}
    aa=n.read(a.runs/f'{panel}-aa.tsv',plan=ref)
    sample=n.read(a.runs/f'{panel}-ends10.tsv',plan=ref)
    assert sample.keys()==aa.keys()
    drift=n.drift(aa)
    return {k:(v,n.direction(v,drift)) for k,v in sample.items()}
def display(label,items):
    rows={k:v[0] for k,v in items.items()}
    _,c,cpu,wall,*_=n.summarize(rows,(0,0))
    flags=Counter(v[1] for v in items.values())
    print(f'{label:30} {c:4} {cpu:+7.2%} {wall:+7.2%} {flags[-1]:3} {flags[1]:3}')
print(f'{"panel":30} APIs    gCPU   gWall   -   +')
west={}
for panel in ('fresh-eval','confirm-eval','hold-eval'):
    west.update(read(panel))
cell='external/de-short-mixed-small/find'
print(cell,'CPU pairs',*[f'{math.expm1(v[0]):+.2%}' for v in west[cell][0]])
for suffix in ('mixed','mixed-small'):
    for mode,methods in (('all',['find_all_into','match_ids_into']),('find',['find']),('witness',['is_match']),('batchAll',['batch_match_ids','batch_find_all']),('batchFirst',['batch_find'])):
        display(suffix+' long '+mode,{k:v for k,v in west.items() if f'-long-{suffix}/' in k and k.rsplit('/',1)[1] in methods})
display('novel-s',read('novel-s'))
for panel in ('outside-first','outside-all','held-git','held-gtk','held-vim','held-pyo','held-jni'):
    f=a.runs/f'{panel}-ends10.tsv'
    if not f.exists():
        print(panel,'pending')
        continue
    r=read(panel)
    if panel.startswith('outside'):
        display(panel+' literals',{k:v for k,v in r.items() if any('-'+family+'/' in k for family in ('raw16','short48','top97'))})
        continue
    for batch in (False,True):
        for control in (False,True):
            display(panel+(' batch' if batch else ' single')+(' control' if control else ' active'),
                {k:v for k,v in r.items() if ('-control64/' in k)==control and ('/batch_' in k)==batch})
for panel in ('held-git','held-gtk','held-vim','held-pyo','held-jni'):
    f=a.runs/f'{panel}-ends10.tsv'
    if not f.exists():
        continue
    clock={}
    sample=n.read(f,clocks=clock)
    print(panel,'wall/CPU factors and disagreement p90',*(round(x,2) for x in n.clock_summary(clock)))
    for k,v in sample.items():
        cpu,wall=(math.expm1(statistics.median(col)) for col in zip(*v))
        if cpu>0.05 or (wall>0.50 and cpu<0):
            print(k, f'{cpu:+.2%}',f'{wall:+.2%}', 'CPU pairs', *[f'{math.expm1(z[0]):+.2%}' for z in v])
