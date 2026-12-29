"""Summarize costs by query contract and panel with identical per-panel A/A controls."""
import functools
import math
from collections import defaultdict,Counter
from pathlib import Path
import statistics
import sys
root=Path(__file__).resolve().parent
sys.path.insert(0,str(root.parents[1]/'scripts/perf'))
import native_report as n

panels={
    'mixed expressions':'natural-other natural-cjk natural-other-batch natural-cjk-batch',
    'mixed western':'hold-eval confirm-eval fresh-eval',
    'ordinary':'rules-eval',
    'unseen words':'unseen unseen-batch',
    'extra languages':'language-s language-b',
    'case variety':'novel-s novel-b novel-hold-s novel-hold-b',
    'mixed scripts':'diverse',
    'different script':'diverse-away',
    'UD controls':'real-eval-real real-eval-real-batch',
    'built-ins':'core-eval core-eval-batch',
}

@functools.cache
def read(panel,v):
    schedule={}
    control=n.read(root/'runs'/f'{panel}-aa.tsv',plan=schedule)
    base={}
    sample=n.read(root/'runs'/f'{panel}-{v}.tsv',plan=schedule,baselines=base)
    assert sample.keys()==control.keys(),panel
    return sample,base,n.drift(control)

def report(label,groups,v='isolated',skip=(),select=lambda key:True):
    modes=defaultdict(dict)
    for group in groups.split():
        sample,base,noise=read(group,v)
        for key,pairs in sample.items():
            if key.rsplit('/',1)[0] in skip or not select(key):continue
            api=key.rsplit('/',1)[-1].partition('@')[0]
            mode='batch' if api.startswith('batch_') else 'build' if api=='build' else 'single'
            assert key not in modes[mode], (group,key)
            modes[mode][key]=pairs,base[key],n.direction(pairs,noise)
    for mode in ['single','batch','build']:
        if mode not in modes:continue
        rows=modes[mode]
        samples={k:x[0] for k,x in rows.items()}
        baselines={k:x[1] for k,x in rows.items()}
        f,c,cpu,wall,*_=n.summarize(samples,(0,0))
        flags=Counter(x[2] for x in rows.values())
        unit,uwall,largest,share=n.cost_mix(samples,baselines,replay=False)
        rp,rwall,*_=n.cost_mix(samples,baselines,replay=True)
        print(f'{label:19} {mode:6} {f:3} {c:4} {cpu:+7.2%} {wall:+7.2%} {unit:+7.2%} {uwall:+7.2%} {rp:+7.2%} {rwall:+7.2%} {flags[-1]:3} {flags[1]:3} {share:5.1%} {largest}')

if __name__=='__main__':
    print('panel               mode   fix APIs    gCPU   gWall    unit   uWall  replay   rWall   -   +   top largest baseline CPU contributor per unit')
    if len(sys.argv)>1:
        report(sys.argv[1],' '.join(sys.argv[2:]),sys.argv[1])
    else:
        for name,p in panels.items():
            report(name,p)
        report('mixed non-CJK','natural-other natural-other-batch')
        report('mixed CJK','natural-cjk natural-cjk-batch')
        report('without dense','core-eval core-eval-batch',skip={'mixed-rules/8192-t25-dense'})
