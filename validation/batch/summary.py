"""Summarize paired results and validate the matching A/A schedule."""
import math
from pathlib import Path
import native_report as n
import sys

base=Path(__file__).resolve().parent
root=Path(sys.argv[1]) if len(sys.argv)>1 else base
print("variant panel fixtures cells gCPU gWall unitCPU unitWall passCPU passWall lower higher AAcpu AAwall")
for path in sorted((root/'runs').glob('*.tsv')):
    panel,variant=path.stem.rsplit('-',1)
    if variant=='aa':continue
    layout={}
    aa=n.read(path.with_name(panel+'-aa.tsv'),plan=layout)
    drift=n.drift(aa)
    costs={}
    ab=n.read(path,plan=layout,baselines=costs)
    assert set(ab)==set((base/'plans'/(panel+'.txt')).read_text().splitlines())
    groups={'':ab}
    if panel.startswith(('fresh','confirm','hold','novel-chunk','natural-')):
        for k in ab:
            label = k.split(':')[-1] if '@' in k else k.split('/')[1].split('-')[1]
            groups.setdefault(label,{})[k]=ab[k]
    for label,entries in sorted(groups.items()):
        f,c,cpu,wall,wins,losses=n.summarize(entries,drift)
        unit=n.cost_mix(entries,costs,replay=False)
        replay=n.cost_mix(entries,costs,replay=True)
        print(variant,panel+('/'+label if label else ''),f,c,*[f'{v:+.2%}' for v in [cpu,wall,*unit[:2],*replay[:2]]],wins,losses,*[f'{math.expm1(v):.2%}' for v in drift])
