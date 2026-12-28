from pathlib import Path
import sys,math
root=Path(__file__).resolve().parent
sys.path.insert(0,str(root.parent/'large-tree'/'scripts'/'perf'))
import native_report as n
for plan in ['hazards','scripts-large-repeat']:
 base=root if plan=='hazards' else root.parent/'runs'
 layout={}
 aa,bb=(n.read(base/f'{plan}-{k}.tsv',plan=layout) for k in ['aa','lane3'])
 drift=n.drift(aa)
 print(plan,[round(100*math.expm1(x),2) for x in drift])
 for cell,pairs in bb.items():
  scores=[math.expm1(n.statistics.median(c)) for c in zip(*pairs)]
  print(f'{cell:42} {scores[0]:+7.2%} {scores[1]:+7.2%} {n.direction(pairs,drift):2}')
