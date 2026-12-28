from pathlib import Path
import sys,statistics as st, math,random
sys.path.insert(0,"scripts/perf")
import native_report as n
root=Path(__file__).resolve().parent
risk=set()
for table in ("extensions","quick","batch","ablate"):
 data=n.read(root/("flowavx1-"+table+".tsv"))
 for name,pairs in data.items():
  if name.startswith('corpus-holdout/zh-short') or math.expm1(st.median(v[0] for v in pairs))>0.08:
   risk.add(name)
lst=sorted(risk)
random.Random(8893).shuffle(lst)
(root/"risk.txt").write_text('\n'.join(lst)+'\n')
