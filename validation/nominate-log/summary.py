import math
from pathlib import Path
import statistics as st
import sys
sys.path.insert(0,'scripts/perf')
import native_report as n
for f in sys.argv[1:]:
 c=n.read(Path(f))
 groups={}
 for k,p in c.items():
  vals=list(map(st.median,zip(*p)))
  a,b,d=k.split('/')
  if a in ('edited','raw'): key=(a, b if b in ('veto','empty','miss') else ('complete_at_nomination' if b in ('raw1','fold2') else 'complete_after_nomination'))
  else: key=(a,d)
  groups.setdefault(key,[]).append(vals)
 print(f)
 for key,values in groups.items():
  print(*key,len(values),*(f"{math.expm1(st.mean(v)):+.2%}" for v in zip(*values)))
