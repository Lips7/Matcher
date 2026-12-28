import math, sys, statistics
from pathlib import Path
from collections import defaultdict
p=Path(__file__).resolve().parent
sys.path.insert(0,str(p.parent/'witness/scripts/perf'))
import native_report as rep
def load(name):
    return rep.read(p/(name+'.tsv'))
def group(cell):
    suite,key,api=cell.split('/')
    if api == 'build': return ['build']
    if key.startswith('syn-'):
        return ['generated','generated '+key.rsplit('-',1)[1]]
    if key.startswith('pos-'):
        return ['positions','positions '+key.rsplit('-',1)[1],'positions '+'-'.join(key.split('-')[-2:])]
    if suite.startswith('varied'): return ['varied']
    if suite.startswith('corpus'): return ['original',suite]
    return ['UD','UD '+key.rsplit('-',1)[1],'UD '+key.split('-')[1], 'UD '+'-'.join(key.split('-')[1:]), 'UD '+api]
for file,control in zip(sys.argv[1::2],sys.argv[2::2]):
    data=load(file); ref=load(control)
    print(file)
    assert data.keys() <= ref.keys()
    groups=defaultdict(dict)
    for cell, ratios in data.items():
        for k in group(cell):groups[k][cell]=ratios
    print('group\tn\tCPU\twall\tCPU_drift\twall_drift\tfaster\tslower')
    for g,cells in sorted(groups.items()):
        drift=rep.drift({k:ref[k] for k in cells})
        n,t,c,w,f,s=rep.summarize(cells,drift)
        dc,dw=map(math.expm1,drift)
        print(f'{g}\t{t}\t{c:+.2%}\t{w:+.2%}\t{dc:.2%}\t{dw:.2%}\t{f}\t{s}')
    scores=[]
    for k,ratios in data.items():
        cpu,wall=map(statistics.median,zip(*ratios))
        scores.append((math.expm1(cpu),math.expm1(wall),k))
    print('Top CPU regressions')
    for c,w,k in sorted(scores,reverse=True)[:10]:print(f'{k}\t{c:+.2%}\t{w:+.2%}')
