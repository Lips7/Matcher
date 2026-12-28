from pathlib import Path
from statistics import geometric_mean
import sys
L=Path(__file__).resolve().parent
for run in sys.argv[1:]:
 print(run)
 groups={}
 for line in (L/f"{run}.log").read_text().splitlines()[1:]:
  c,delta,_,blocks,*other=line.split('\t')
  suite,case,api=c.split('/')
  if suite=='external':
   if case.startswith('width-'):
    keys=[f'width{case.split("-")[-1]}','wide']
   else:
    mode,b,w=case.split('-')
    keys=[f'{mode}-{b}',f'{mode}-{b}-{w}',f'width{w}']
  else:
   keys=[suite,suite+'-'+case]
  for k in keys:
   groups.setdefault(k,[]).append(float(delta[:-1])/100+1)
 for k,values in sorted(groups.items()):
  print(f'{k}\t{len(values)}\t{(geometric_mean(values)-1)*100:+.1f}%\t{(min(values)-1)*100:+.1f}%\t{(max(values)-1)*100:+.1f}%')
