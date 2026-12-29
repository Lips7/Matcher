import sys
from pathlib import Path
sys.path.insert(0,str(Path('tree/scripts/perf')))
from native_report import read, drift, summarize,direction
from math import expm1
from statistics import median
from collections import defaultdict
def summary(panel,which,control='aa'):
 plan={}
 data=read(Path(f'{panel}-{which}.tsv'),plan=plan)
 ref=read(Path(f'{panel}-{control}.tsv'),plan=plan)
 noise=drift(ref)
 print(f'{panel} {which} A/A p90 drift {expm1(noise[0]):.2%} CPU, {expm1(noise[1]):.2%} wall')
 def group(label,cells):
  n,k,ch,w,l,h=summarize(cells,noise)
  print(f'{label:20s} {n:3d} {k:3d} {ch:+8.2%} {w:+8.2%} {l:3d} {h:3d}')
 print('Group                Cases APIs    CPU       wall     low high')
 group('control',ref);group('all',data)
 groups=defaultdict(dict)
 for key,v in data.items():
  suite,case,api=key.split('/')
  lang,freq,length=case.split('-')
  if panel in ('std-clean','scripts') and lang not in ('latin','ascii'):groups['unicode'][key]=v
  if lang.startswith(('zh','ja','ko')):groups['CJK'][key]=v
  for label in [lang,freq,length,api]: groups[label][key]=v
 for label,v in sorted(groups.items()):group(label,v)
 print('Largest increases, absolute CPU ns per unit in log')
 rows=sorted(((expm1(median(x[0] for x in pairs)),key,direction(pairs,noise)) for key,pairs in data.items()),reverse=True)
 for delta,key,d in rows[:10]:
  if delta<=0:break
  print(f'{key:50s} {delta:+7.2%} {d}')
if __name__=='__main__': summary(*sys.argv[1:])
