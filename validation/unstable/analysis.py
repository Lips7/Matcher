"""Summarize paired reports, with independent marginal medians as weights."""
from pathlib import Path
from statistics import median,mean
from collections import defaultdict
from math import expm1
import csv,sys
D=Path(__file__).resolve().parent
sys.path[:0]=[str(x/'scripts/perf') for x in [D/'tree',Path.cwd(),*D.parents]]
import native_report as n

def summarize(group,variant):
 base='lean-aa' if variant != 'trial' else 'aa'
 plan={}
 controls=n.read(D/f'runs/{group}-{base}.tsv',plan=plan)
 path=D/f'runs/{group}-{variant}.tsv'
 cells=n.read(path,plan=plan)
 assert set(cells)==set((D/f'plans/{group}.txt').read_text().splitlines())
 cpu,wall=noise=n.drift(controls)
 times=defaultdict(lambda: [[],[]])
 units={}
 for r in csv.DictReader(path.open(),delimiter='\t'):
  k=r['cell'];units[k]=int(r['units_per_pass'])
  times[k][int(r['side'])].append(int(r['cpu_ns'])/int(r['passes'])/units[k])
 data=defaultdict(list)
 for k,values in cells.items():
  c,w=map(median,zip(*values)); direction=n.direction(values,noise)
  a,b=map(median,times[k]); row=(c,w,direction,a,b,units[k])
  _,case,op=k.split('/');lang,size,band=case.split('-')
  changed=(group != 'natural-control-s' and (not group.startswith('novel') or lang=='el' or band!='case24'))
  shape='changing' if changed else 'stable'
  for item in ['total',lang,op,size,band,lang+'/'+op,lang+'/'+size,shape,shape+'/'+op]:
   data[item].append(row)
 print(f'{group} {variant} | control {base} CPU {expm1(cpu):.2%} elapsed {expm1(wall):.2%}')
 print('population                     n   CPU       wall      faster   slower  A ns/unit   B ns/unit weighted   replay')
 for k,rows in sorted(data.items(),key=lambda r:(r[0]!='total','/' in r[0],r[0])):
  c,w,d,a,b,u=zip(*rows)
  def weighted(by_row):
   return sum(expm1(x)*t*n**by_row for x,t,n in zip(c,a,u))/sum(t*n**by_row for t,n in zip(a,u))
  print(f'{k:26} {len(rows):4} {expm1(mean(c)):+8.2%} {expm1(mean(w)):+8.2%} {d.count(-1):8} {d.count(1):8} {mean(a):10.1f} {mean(b):10.1f} {weighted(0):+8.2%} {weighted(1):+8.2%}')
 print()

if __name__=='__main__':
 for variant in ['trial','merged','compact','third']:
  for group in ['natural-control-s','natural-s','natural-b','natural-build','natural-ko-s','natural-ko-b','natural-ko-build','novel-s','novel-b','novel-build','novel-hold-s','novel-hold-b','novel-hold-build','language-s','language-b','language-build']:
   if (D/f'runs/{group}-{variant}.tsv').exists():summarize(group,variant)
