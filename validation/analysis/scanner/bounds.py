"""Inspect compiled extension density on candidate dictionary shapes. No queries."""
import model
from pathlib import Path
for fam,rel in model.plan.families.items():
    root=model.plan.S/rel/'external'
    for name in sorted({row.split('\t')[0] for row in (root/'index.tsv').read_text().splitlines()}):
        r=model.data.get(name)
        if not r or not int(r['tables']) or r['width'] not in {'long','all'}:continue
        g,*_=model.plan.parse((root/(name+'.rules')).read_text().splitlines())
        keys=[k.encode() for k,rows in g.items() for _ in rows]
        if len(keys)<16 or min(map(len,keys))>=4:continue
        m=model.plan.Machine(g)
        _,_,ext,c=model.shape(m)
        cut=len({k[-4:] for k in keys if len(k)>4})
        exact=len({k for k in keys if len(k)<=4})
        print(name, len(g),c['cells'],cut,exact,c['branches'],f"{cut/c['cells']:.3%}",f"{exact/len(g):.2%}",f"{c['branches']/len(g):.2f}")
