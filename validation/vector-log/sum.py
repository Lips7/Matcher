from pathlib import Path
from statistics import median,geometric_mean
import sys
v=Path(__file__).parent
for f in sys.argv[1:]:
 rows=[r.split('\t') for r in (v/(f+'.log')).read_text().splitlines()[1:]]
 def group(name, rows):
  if not rows:return
  rs=[float(r[1][:-1]) for r in rows]
  wins=sum(x<-5 for x in rs); bad=sum(x>5 for x in rs)
  print(f'{name:17} {len(rs):>4}  {100*(geometric_mean(1+x/100 for x in rs)-1):>6.2f}%  {median(rs):>6.2f}%   {wins:>3} {bad:>3}   {min(rs):>6.2f}%  {max(rs):>6.2f}%')
 print(f+'          N    GM        med      win loss    best    worst')
 group('all',rows)
 for s in ['is_match','find_any','/ascii-literal-32/','han-literal','/en-long','-early','-dense','-mostly','-scatter','-natural','-near','-bursts','-prelude','-alternating']:
  group(s,[r for r in rows if s in r[0]])
