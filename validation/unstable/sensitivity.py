"""CPU cost sensitivity by operation mix; each query length, frequency, and dictionary has equal weight."""
from analysis import n, D, defaultdict, csv, median, mean, expm1

def examine(group,v):
 p=D/f'runs/{group}-{v}.tsv'
 if not p.exists(): return
 a=D/f'runs/{group}-{"aa" if v=="trial" else "lean-aa"}.tsv'
 plan={}; n.read(a,plan=plan); pairs=n.read(p,plan=plan)
 observations=defaultdict(list)
 for r in csv.DictReader(p.open(),delimiter='\t'):
  if r['side']=='0':
   observations[r['cell']].append(int(r['cpu_ns'])/int(r['passes'])/int(r['units_per_pass']))
 ops=defaultdict(lambda:defaultdict(list))
 for k,values in pairs.items():
  _,case,op=k.split('/')
  lang,size,kind=case.split('-')
  weight=median(observations[k]); delta=weight*expm1(median(c for c,w in values))
  for i in ['all',lang,size,kind]:
   ops[i][op].append((weight,delta))
 print(group,v)
 print('                           single is_match share across calls')
 print('class           base bool    base other   delta bool    delta other        25%       50%      75%       90%       95%    zero delta')
 for k,sub in sorted(ops.items()):
  yes=sub['is_match']
  other=sum((xs for z,xs in sub.items() if z!='is_match'),[])
  assert len(other)==3*len(yes)
  c,x=map(mean,zip(*yes));d,y=map(mean,zip(*other))
  effects=[(p*x+(1-p)*y)/(p*c+(1-p)*d) for p in [.25,.5,.75,.9,.95]]
  cross='-'
  if x*y<0:cross=f'{y/(y-x):7.1%}'
  print(f'{k:13} {c:12.1f} {d:12.1f} {x:11.1f} {y:12.1f}',*(f'{e:+9.2%}' for e in effects),cross)
 print()
for v in ['trial','merged','compact','third']:
 for panel in ['natural-control-s','natural-s','natural-ko-s','novel-s','language-s','novel-hold-s']:
  examine(panel,v)
