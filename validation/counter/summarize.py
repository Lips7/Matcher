from pathlib import Path
import csv, math, statistics as st, sys
d=Path(__file__).resolve().parent
sys.path.insert(0,str(d.parent/'counter-tree/scripts/perf'))
import native_report as nr
for scene in ['cases','controls']:
    for candidate in ['old','many','conditional','direct','static']:
        f=d/f'{candidate}-{scene}.tsv'
        c=d/f'{"ab" if candidate in ("direct","static") else "aa"}-{scene}.tsv'
        if not f.is_file() or not c.is_file():continue
        plan={}
        try:
            drift=nr.drift(nr.read(c,plan=plan))
            data=nr.read(f,plan=plan)
        except ValueError as e:print(e);continue
        if candidate=='old':
            data={k:[(-cpu,-w) for cpu,w in v] for k,v in data.items()}
        print(candidate,scene,"A/A drift",*(f'{math.expm1(i):.2%}' for i in drift))
        units={}
        for r in csv.DictReader(f.open(),delimiter='\t'):
            n=int(r['passes'])*int(r['units_per_pass'])
            u=units.setdefault(r['cell'],[[],[]])
            u[int(r['side'])].append(int(r['cpu_ns'])/n)
        with (d/f'{candidate}-{scene}-summary.tsv').open('w') as out:
            print('cell','relative_cpu','relative_wall','direction','baseline_ns','new_ns',file=out,sep='\t')
            for k,v in sorted(data.items()):
                cpu,wall=[math.expm1(st.median(vs)) for vs in zip(*v)]
                n0,n1=map(st.median,units[k])
                if candidate=='old':n0,n1=n1,n0
                print(k,f'{cpu:+.2%}',f'{wall:+.2%}',nr.direction(v,drift),f'{n0:.2f}',f'{n1:.2f}',file=out,sep='\t')
        for a in ['', 'veto','reversed','late','multi','wide','logic','mixed','topics','choices','localized','exceptions']:
            for b in ['','-short-','-medium-','-long-']:
                cases={k:v for k,v in data.items() if a in k and b in k}
                if not cases:continue
                n,m,cpu,wall,l,h=nr.summarize(cases,drift)
                print(f'{a or "all":12s} {b.strip("-") or "all":8s} {n:3} {cpu:+.2%} {wall:+.2%} {l} {h}')
