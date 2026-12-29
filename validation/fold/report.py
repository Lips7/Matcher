"""Compute same-CPU control, direction flags and baseline-cost sensitivities."""
import csv, math, sys
from pathlib import Path
from collections import defaultdict
from statistics import median
root = Path(__file__).resolve().parent
import native_report as n

def report(case,label):
 layout={}
 ctrl=n.read(root/'runs'/f'{case}-aa.tsv',plan=layout)
 data=root/'runs'/f'{case}-{label}.tsv'
 observed=n.read(data,plan=layout)
 noise=n.drift(ctrl)
 slices=defaultdict(dict)
 weights=defaultdict(list)
 with data.open() as f:
  for r in csv.DictReader(f,delimiter='\t'):
   if r['side']=='0': weights[r['cell']].append(int(r['cpu_ns'])/(int(r['passes'])*int(r['units_per_pass'])))
 print(f'{case}-{label}   p90 CPU {math.expm1(noise[0]):.2%} wall {math.expm1(noise[1]):.2%}')
 print('                fix APIs      CPU     wall  low high   volume')
 for c,p in observed.items():
  suite,name,api=c.split('/')
  mode='batch' if api.startswith('batch_') else 'build' if api=='build' else 'single'
  groups=[mode,api]
  if suite=='external':
   lang,length,family=name.split('-',2)
   groups.extend([lang,length,family,lang+'-'+length,lang+'-'+family])
   if family.startswith(('head','tail')): groups.extend([family[:4],family[4:]])
  else: groups.append(suite)
  for key in set(groups): slices[key][c]=p
 for key in sorted(slices,key=lambda s:(-len(slices[s]),s)):
  subset=slices[key]
  nf,nc,c,w,l,h=n.summarize(subset,noise)
  volume=sum(median(weights[cell])*math.expm1(median(x[0] for x in p)) for cell,p in subset.items())/sum(median(weights[cell]) for cell in subset)
  print(f'{key:15} {nf:3} {nc:4} {c:+8.2%} {w:+8.2%} {l:4} {h:4} {volume:+8.2%}')
 for c,p in observed.items():
  if n.direction(p,noise)>0:
   print('up', c, *(f'{math.expm1(median(a)):+.2%}' for a in zip(*p)))
if __name__=='__main__':
 for label in sys.argv[2:]:
  report(sys.argv[1],label)
