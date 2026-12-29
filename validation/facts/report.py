"""Recheck the complete raw A/A and A/B samples using Matcher's native_report."""
from collections import defaultdict
from pathlib import Path
import native_report as n

root = Path(__file__).resolve().parent
print('worker  panel        mode   length    cases cells     CPU    wall   uCPU  uWall   rCPU  rWall  down up')
for label in (root / 'results/labels').read_text().splitlines():
    cpu,panel,worker,base,cand,ms,blocks,pairs = label.split()
    if worker == 'aa':
        continue
    plan = {}
    times = {}
    controls = n.read(root / 'runs' / (panel+'-aa.tsv'), plan=plan)
    samples = n.read(root / 'runs' / (panel+'-'+worker+'.tsv'), plan=plan, baselines=times)
    expected = (root / 'plans' / (panel + '.txt')).read_text().splitlines()
    assert len(samples) == len(expected) and set(samples) == set(expected)
    assert all(len(rows)==int(pairs) for rows in samples.values())
    drift = n.drift(controls)
    groups = defaultdict(dict)
    for cell, observations in samples.items():
        api = cell.rsplit('/',1)[1]
        mode = 'batch' if api.startswith('batch_') else 'single'
        groups[mode,'all'][cell] = observations
        if cell.startswith('external/'):
            size = cell.split('/')[1].split('-')[1]
            groups[mode,size][cell] = observations
    for (mode, size),sub in sorted(groups.items()):
        if mode=='batch' and size!='all' and len(sub)==len(groups[mode,'all']):
            continue
        fix,cells,c,w,lo,hi=n.summarize(sub,drift)
        unit,uw,_,_=n.cost_mix(sub,times,replay=False)
        replay,rw,_,_=n.cost_mix(sub,times,replay=True)
        print(f'{worker:7} {panel:12} {mode:6} {size:8} {fix:5} {cells:4} {c:+7.2%} {w:+7.2%} {unit:+7.2%} {uw:+7.2%} {replay:+7.2%} {rw:+7.2%} {lo:4} {hi:3}')
