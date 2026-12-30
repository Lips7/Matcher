import csv,statistics as st,math
from pathlib import Path
import native_report as n
root=Path(__file__).resolve().parent
weights={(r['panel'],r['cell']):float(r['ns']) for r in csv.DictReader((root/'package/validation/costs/weights.tsv').open(),delimiter='\t')}
for op in ('is_match','batch_is_match','find_all_into','batch_find_all'):
    rows=[]
    for plan in sorted((root/'combined/plans').glob('*.txt')):
        if not any((plan.stem,k) in weights and k.endswith('/'+op) for k in plan.read_text().splitlines()):continue
        path=root/'combined/runs'
        aa=n.read(path/(plan.stem+'-aa.tsv'))
        ab=n.read(path/(plan.stem+'-joint26.tsv'))
        noise=n.drift(aa)
        for key,pairs in ab.items():
            if key.endswith('/'+op) and (plan.stem,key) in weights:
                w=weights[plan.stem,key]
                delta=math.expm1(st.median(p[0] for p in pairs))
                rows.append((w*delta,w,key,delta,n.direction(pairs,noise)))
    assert len(rows)==387
    total=math.fsum(r[1] for r in rows)
    for d,w,k,v,status in sorted(rows,reverse=True)[:8]:print(op,k,f'{v:+.2%}',f'{d/total:+.2%}',status)
