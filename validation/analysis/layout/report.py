#!/usr/bin/env python3
"""Audit matched proof, units, CPU, schedules and predeclared cell membership, then summarize."""
import csv, math, os, statistics, sys
from pathlib import Path
sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(os.environ.get('MATCHER_REPO',Path(__file__).resolve().parents[3]))/'scripts/perf'))
import native_report as nr
PADS=(0,16,32,48)
def report(out):
    groups={}
    plans={}
    for panel,group,key in csv.reader((out/'panel.tsv').open(),delimiter='\t'):
        for api in ('find','is_match'):
            cell=key+'/'+api
            if cell in groups:raise ValueError('duplicate planned cell')
            groups[cell]=group
            plans.setdefault(panel,set()).add(cell)
    samples={p:{} for p in PADS}
    base={p:{} for p in PADS}
    common={}
    for panel,expected in plans.items():
        plan={}
        for pad in PADS:
            s=nr.read(out/f'{panel}-{pad}.tsv',plan=plan,baselines=base[pad])
            if set(s)!=expected:raise ValueError(f'unplanned cells {panel} {pad}')
            samples[pad].update(s)
            schedule,signatures=plan['schedule']
            meta=(schedule,{proof[0] for _,_,proof in signatures})
            if common.setdefault('layout',meta)!=meta:raise ValueError('panels have different CPU or schedule')
    noise=nr.drift(samples[0])
    print('Matched all four offsets for',len(groups),'cells, verified same workload signatures, CPU, schedule and proof.')
    print('A/A p90 drift CPU %+.2f%% wall %+.2f%%'%tuple(100*math.expm1(v) for v in noise))
    print('pad group fixtures cells geometric_CPU geometric_wall unit_CPU unit_wall down up')
    for pad in PADS:
        for group in ['all','exposed','null',*sorted(set(groups.values()))]:
            def include(label):
                if group=='all':return True
                if group=='exposed':return not label.startswith('null')
                if group=='null':return label.startswith('null')
                return label==group
            s={k:v for k,v in samples[pad].items() if include(groups[k])}
            fixtures,count,cpu,wall,down,up=nr.summarize(s,noise)
            doccpu,docwall,*_=nr.cost_mix(s,base[pad],replay=False)
            print(pad,group,fixtures,count,*(f'{v:+.2%}' for v in (cpu,wall,doccpu,docwall)),down,up)
    print('group cell med_base_ns/doc CPU_ratio_0_16_32_48 wall_ratio_0_16_32_48 joint_sign_0_16_32_48')
    for k,g in groups.items():
        ref=statistics.median(x[k][1][0]/x[k][0] for x in base.values())
        detail=[samples[p][k] for p in PADS]
        ratios=[math.expm1(statistics.median(t[i] for t in pairs)) for i in (0,1) for pairs in detail]
        print(g,k,f'{ref:.2f}',*(f'{v:+.2%}' for v in ratios),*(nr.direction(pairs,noise) for pairs in detail))
if __name__=='__main__':report(Path(sys.argv[1]))
