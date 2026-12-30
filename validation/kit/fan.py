"""Isolate the work caused by the first hit on a shared condition, outside the speed suite."""
from pathlib import Path
from random import Random
import sys
root=Path(sys.argv[1])
dest=root/'data/external'
dest.mkdir(exist_ok=True,parents=True)
(root/'plans').mkdir(exist_ok=True)
rows=[]
cases=[]
for n in (32,128,512,2048,8192):
    for relation,op in [('veto','~'),('required','&')]:
        rules=[f"key{i:05d}"+op+r"\bstop\b" for i in range(n)]
        for case,text in [('single','stop'),('none','noop'),('pick','stop key00001')]:
            k=f"{relation}-{case}-{n}"
            rows.append(f"{k}\tmixed\t32\t{n}")
            (dest/(k+'.rules')).write_text('\n'.join(rules)+'\n')
            (dest/(k+'.docs')).write_text((text+'\n')*32)
            cases.append('external/'+k+'/match_ids_into')
Random(4214).shuffle(cases)
(dest/'index.tsv').write_text('\n'.join(rows)+'\n')
(root/'plans/fan.txt').write_text('\n'.join(cases)+'\n')
