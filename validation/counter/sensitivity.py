"""Scheduling diagnostic for direct runtime and compile-time proof trials."""
import csv, sys, math, statistics as st
from pathlib import Path
from collections import defaultdict
d=Path(__file__).resolve().parent
sys.path.insert(0,str(d.parent/'counter-tree/scripts/perf'))
import native_report as nr
for trial in ['ab','direct','static']:
    p=d/f'{trial}-controls.tsv'
    grouped=defaultdict(list)
    for row in csv.DictReader(p.open(),delimiter='\t'):
        grouped[row['cell'],row['pair'],row['block']].append(row)
    filtered=defaultdict(list)
    for (cell,pair,_),rows in grouped.items():
        if len(rows)!=4 or any(int(r['wall_ns'])>1.15*int(r['cpu_ns']) for r in rows):continue
        cpu=[sum(int(r['cpu_ns']) for r in rows if r['side']==side) for side in ('0','1')]
        filtered[cell,pair].append(math.log(cpu[1]/cpu[0]))
    cases=nr.read(p)
    kept={c:st.mean(st.median(filtered[c,i])for i in ('0','1')) for c in cases if min(len(filtered[c,i])for i in ('0','1'))>=2}
    print(trial)
    for label in ['all','short','medium','long','veto','except-veto','reversed','exceptions','late','mixed']:
        def include(c):
            if label=='all':return True
            if label=='except-veto':return 'veto' not in c
            return label in c
        sel=[c for c in cases if include(c)]
        keptsel=[c for c in sel if c in kept]
        if keptsel:
            def cpu(vals):return f"{math.expm1(st.mean(vals)):+.2%}"
            print(label,len(sel),cpu(st.median(u for u,_ in cases[c])for c in sel),len(keptsel),cpu(st.median(u for u,_ in cases[c])for c in keptsel),cpu(kept[c] for c in keptsel))
