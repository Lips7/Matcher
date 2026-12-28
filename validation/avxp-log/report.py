import sys, math
from pathlib import Path
from statistics import median,fmean
from collections import defaultdict
sys.path.insert(0,"scripts/perf")
import native_report as n
root=Path(__file__).resolve().parent
for table in sys.argv[1:]:
 print(table)
 plan={}
 data=n.read(root/("flowavx1-"+table+".tsv"),plan=plan)
 aa=root/("flowavx0-"+table+".tsv")
 if aa.exists():
  noise=n.drift(n.read(aa,plan=plan))
  print("A/A p90",*(f"{math.expm1(v):+.2%}" for v in noise))
 else:
  print("No matched A/A. Lower/higher omitted")
  noise=None
 groups=defaultdict(dict)
 for name,pairs in data.items():
  suite,case,api=name.split('/')
  def add(label):
   groups[label][name]=pairs
  add('all')
  add(suite)
  add('batch' if api.startswith("batch_") else 'serial')
  if suite.startswith("varied"):
   family='-'.join(case.split('-')[:2])
   add(family)
   if '-probe-' in case:
    shape=case.split('-probe-')[-1]
    add(shape)
    add(shape.split('-')[0])
    add(family+'-'+shape)
    if not family.startswith("ascii"):
     add('unicode-'+shape)
  elif suite.startswith("corpus"):add(case)
 print("group fixtures cells CPU wall lower higher")
 for label,vals in sorted(groups.items(),key=lambda x:(-len(x[1]),x[0])):
  cases,ncells,cpu,wall,f,h=n.summarize(vals,noise or (float('inf'),)*2)
  print(f'{label:>36} {cases:3} {ncells:3} {cpu:+7.2%} {wall:+7.2%}', *( [f,h] if noise else []))
 if noise:
  for k,v in data.items():
   if n.direction(v,noise)>0:print("higher",k,*(f'{math.expm1(x):+.2%}'for x in map(median,zip(*v))))
