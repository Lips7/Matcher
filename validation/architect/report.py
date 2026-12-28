"""Report each first-match panel separately, preserving the matched A/A schedule."""
from pathlib import Path
import sys, statistics, math, collections, csv
D=Path(__file__).resolve().parent
sys.path.insert(0,str(D.parents[2]/'Matcher/scripts/perf'))
import native_report as n
panels=sys.argv[2:] or ('first','batch','core')
tag=sys.argv[1]
stats={r['case']:r for r in csv.DictReader((D/'census.tsv').open(),delimiter='\t')}
for panel in panels:
 control=D/f'{panel}-horizon-stagesparse.tsv'
 sample=D/f'{panel}-horizon-{tag}.tsv'
 layout={}
 a=n.read(control,plan=layout)
 b=n.read(sample,plan=layout)
 drift=n.drift(a)
 print(panel, tag, len(b), 'noise',*(f'{math.expm1(x):+.2%}' for x in drift))
 groups=collections.defaultdict(list)
 for c,pairs in b.items():
  suite,name,api=c.split('/')
  groups['all'].append(c)
  if suite=='external':
   lang,size,band=name.split('-')
   groups[size].append(c)
   groups[size+' '+band].append(c)
   groups[band].append(c)
   if int(stats[name]['nonASCII']) and size!='short':
    groups['mixed'].append(c)
    groups['mixed '+size].append(c)
    groups['mixed '+size+' '+band].append(c)
  else:groups[api].append(c)
 clocks=collections.defaultdict(list)
 for row in csv.DictReader(sample.open(),delimiter='\t'):
  clocks[row['cell'], row['side']].append(int(row['cpu_ns'])/int(row['passes'])/int(row['units_per_pass']))
 for key,rows in sorted(groups.items()):
  costs=[tuple(map(statistics.median,zip(*b[c]))) for c in rows]
  dc,dw=(math.expm1(statistics.mean(ss)) for ss in zip(*costs))
  low=sum(n.direction(b[c],drift)<0 for c in rows)
  high=sum(n.direction(b[c],drift)>0 for c in rows)
  print(f'{key:27} {len(rows):3} {dc:+8.2%} {dw:+8.2%} {low:3} {high:3}')
 print('case cpu wall direction base_ns trial_ns')
 for c,pairs in sorted(b.items()):
  x,y=(math.expm1(statistics.median(col)) for col in zip(*pairs))
  d=n.direction(pairs,drift)
  med=[statistics.median(clocks[c,s]) for s in '01']
  print(f'{c:55} {x:+8.2%} {y:+8.2%} {d:2} {med[0]:7.1f} {med[1]:7.1f}')
