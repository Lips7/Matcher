from pathlib import Path
import sys,csv,statistics,math
sys.path.insert(0,'scripts/perf')
import native_report as nr
e=Path(__file__).resolve().parent
name=sys.argv[1]
for scene in sys.argv[2:]:
    plan={}
    a=e/f'{"full-" if name.startswith("full-") else ""}aa-{scene}.tsv'; b=e/f'{name}-{scene}.tsv'
    if not b.is_file() or not a.is_file():continue
    control=nr.read(a,plan=plan); drift=nr.drift(control)
    data=nr.read(b,plan=plan)
    units={}
    for r in csv.DictReader(b.open(),delimiter='\t'):
        n=int(r['passes'])*int(r['units_per_pass'])
        entry=units.setdefault(r['cell'],[[[],[]],[[],[]]])
        for j,k in enumerate(('cpu_ns','wall_ns')):entry[j][int(r['side'])].append(int(r[k])/n)
    output=[]
    for c,pairs in data.items():
        m=[statistics.median(s) for x in units[c] for s in x]
        u,v=[math.expm1(statistics.median(s)) for s in zip(*pairs)]
        output.append((u,v,c,nr.direction(pairs,drift),*m))
    with (e/f'{name}-{scene}-summary.tsv').open('w') as f:
        print('cell','cpu_delta','wall_delta','direction','cpu0_ns','cpu1_ns','wall0_ns','wall1_ns',sep='\t',file=f)
        for u,v,c,d,*m in sorted(output,reverse=True):
            print(c,f'{u:+.2%}',f'{v:+.2%}',d,*[f'{x:.2f}' for x in m],sep='\t',file=f)
    for cat in ['','short','medium','long','topics','choices','exceptions','localized','raw','norm','mixed-small','mixed/','direct','positive','negative','counted','veto','rare','wide','dense','sparse','is_match','find_any','match_ids_into','find_all_into','/find']:
        cells={c:p for c,p in data.items() if cat in c and (cat not in ('/find',) or c.endswith(cat))}
        if not cells:continue
        n,k,cpu,wall,l,h=nr.summarize(cells,drift)
        print(scene,cat or 'all',n,k,f'{cpu:+.2%}',f'{wall:+.2%}',l,h)
