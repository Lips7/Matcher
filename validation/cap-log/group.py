import sys,math,statistics as st
from pathlib import Path
for i in sys.argv[1:]:
 labels={}
 for name in Path(i).read_text().splitlines()[1:]:
    s,u,*rest=name.split('\t');v=float(u[:-1])/100
    fields=s.partition('/')[2].split('-')
    for key in fields[1:4]+['all']:
       labels.setdefault(key, []).append(math.log1p(v))
 print(i.split('/')[-1],*[k+':'+format(math.expm1(st.mean(v)),'+.1%') for k,v in sorted(labels.items())])
