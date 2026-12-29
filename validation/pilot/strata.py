"""Separate active and control workloads. Report same-source variants together."""
from summary import root, read, report, n
from pathlib import Path
from collections import defaultdict

family = root.name
variants = {'pilot':['head10','live10'], 'ends':['ends10'], 'statebench':['state10']}[family]
def timing(k):
    return k.rsplit('/', 1)[-1].startswith('batch_')

def sensitivity(v, selected, title):
    calls = {False:{}, True:{}}
    baselines = {False:{}, True:{}}
    for panel in selected:
        rows,base,noise = read(panel,v)
        for k,pairs in rows.items():
            assert k not in calls[timing(k)]
            calls[timing(k)][k] = pairs
            baselines[timing(k)][k] = base[k]
    for batch,data in calls.items():
        if not data:continue
        corpus = {k:k.split('/')[1].split('-')[1 if k.startswith('external/held-') else 0] for k in data}
        groups = sorted(set(corpus.values()))
        if len(groups) < 2: continue
        print(v,title,'batch' if batch else 'single',len(data),'cells',len(groups),'groups')
        scores = {}
        for omitted in [None,*groups]:
            x = {k:pairs for k,pairs in data.items() if corpus[k] != omitted}
            weights = {k:baselines[batch][k] for k in x}
            eq = n.summarize(x,(0,0))[2:4]
            unit = n.cost_mix(x,weights,replay=False)[:2]
            scores[omitted] = *eq,*unit
        for i,metric in enumerate(['cpu','wall','unit','uWall']):
            lo,hi=(f(groups,key=lambda g:scores[g][i]) for f in (min,max))
            print(f'{metric:6} {scores[None][i]:+.2%} leave-out {lo} {scores[lo][i]:+.2%} .. {hi} {scores[hi][i]:+.2%}')

def show(label,panels,v,cond=lambda k:True):
    report(label,' '.join(panels),v,select=cond)

print('panel               mode   fix APIs    gCPU   gWall    unit   uWall  replay   rWall   -   +   top largest baseline CPU contributor per unit')
for variant in variants:
    print(variant)
    if variant == 'state10':
        for label,group in [('case', 'novel-s novel-hold-s novel-b novel-hold-b'), ('context','natural-other natural-other-batch natural-cjk natural-cjk-batch'),('language','language-s language-b')]:
            panels = group.split()
            show(label, panels, variant)
            for width in ('short','medium','long'):
                show(width,panels,variant,lambda k:f'-{width}-' in k)
            sensitivity(variant,panels,label)
        continue
    held = [f'held-{src}' for src in ['git','gtk','vim','pyo','jni']]
    show('all held',held,variant)
    for group in ('raw64','mix16','mix64','mix128','control64'):
        show(group,held,variant,lambda k:f'-{group}/' in k)
    for api in ('find','is_match','match_ids','find_all'):
        show(api,held,variant,lambda k:k.split('/')[-1].removeprefix('batch_').removesuffix('_into')==api)
    sensitivity(variant,held,'held')
    western = [f'{s}-eval' for s in ('fresh','confirm','hold')]
    western_batch = [p.replace('eval','batch') for p in western]
    for label,panels,bt in [('western',western,False),('batch rows',western_batch,True)]:
        def pick(k):
            return timing(k)==bt
        show(label,panels,variant,pick)
        for size in ('small','ordinary'):
            for width in ('short','medium','long'):
                show(size+' '+width,panels,variant,lambda k:pick(k) and ('-small/' in k)==(size=='small') and f'-{width}-' in k)
    if variant != 'live10':
        for label in ['outside','vector']:
            show(label,[f'{label}-first',f'{label}-all'],variant)
